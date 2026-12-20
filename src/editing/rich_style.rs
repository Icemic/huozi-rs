//! 富文本范围命令与选区状态。编辑器复用已有文档偏移，独立文档调用时才构建偏移表。

use core::cmp::Reverse;
use tiqian::core::geometry::{ScalarOffset, TextRange};

use super::rich_document::{
    RichDocument, RichParagraph, RichSpan, RichStyleRun, push_style_run, sort_spans,
};
use super::rich_selection::DocumentOffsets;
use crate::parser::{DecorationKind, InlineScopeKind, RubyKind, TextStyle};

/// 可局部设置或清除的文字样式字段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextStyleField {
    FontFamilies,
    FontSize,
    Locale,
    FontWeight,
    Italic,
    FontSynthesis,
    BaselineShift,
    InlineAttachment,
    FillColor,
    Stroke,
    Shadow,
}

impl TextStyleField {
    pub(super) fn restore(self, dst: &mut TextStyle, src: &TextStyle) {
        match self {
            Self::FontFamilies => dst.font_families.clone_from(&src.font_families),
            Self::FontSize => dst.font_size = src.font_size,
            Self::Locale => dst.locale.clone_from(&src.locale),
            Self::FontWeight => dst.font_weight = src.font_weight,
            Self::Italic => dst.italic = src.italic,
            Self::FontSynthesis => dst.font_synthesis = src.font_synthesis,
            Self::BaselineShift => dst.baseline_shift = src.baseline_shift,
            Self::InlineAttachment => dst.inline_attachment = src.inline_attachment,
            Self::FillColor => dst.fill_color = src.fill_color,
            Self::Stroke => dst.stroke.clone_from(&src.stroke),
            Self::Shadow => dst.shadow.clone_from(&src.shadow),
        }
    }
}

/// 范围语义类别，用于查询、添加与移除。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKey {
    Background,
    Underline,
    LineThrough,
    Ruby(RubyKind),
    Decoration(DecorationKind),
    Link,
    Technical,
    InlineCode,
    AutoSpaceSuppressed,
    InlineBox,
}

impl ScopeKey {
    pub fn of(kind: &InlineScopeKind) -> Self {
        match kind {
            InlineScopeKind::Background(_) => Self::Background,
            InlineScopeKind::Underline(_) => Self::Underline,
            InlineScopeKind::LineThrough(_) => Self::LineThrough,
            InlineScopeKind::Ruby(style) => Self::Ruby(style.kind),
            InlineScopeKind::Decoration(kind) => Self::Decoration(*kind),
            InlineScopeKind::Link { .. } => Self::Link,
            InlineScopeKind::Technical => Self::Technical,
            InlineScopeKind::InlineCode(_) => Self::InlineCode,
            InlineScopeKind::AutoSpaceSuppressed => Self::AutoSpaceSuppressed,
            InlineScopeKind::InlineBox(_) => Self::InlineBox,
        }
    }
}

/// 工具栏开关类样式的选区状态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StyleState {
    #[default]
    Disabled,
    Inactive,
    Active,
    Mixed,
}

impl StyleState {
    pub fn is_enabled(self) -> bool {
        self != Self::Disabled
    }

    pub fn is_active(self) -> bool {
        self == Self::Active
    }
}

/// 带值样式的选区状态。部分覆盖或属性值不同时返回 `Mixed`。
#[derive(Clone, Debug, PartialEq)]
pub enum StyleValueState<T> {
    Disabled,
    Inactive,
    Active(T),
    Mixed,
}

impl<T> StyleValueState<T> {
    pub fn is_enabled(&self) -> bool {
        !matches!(self, Self::Disabled)
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Active(_))
    }

    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Active(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_value(self) -> Option<T> {
        match self {
            Self::Active(value) => Some(value),
            _ => None,
        }
    }
}

/// 二分定位首尾段，只遍历选区内有显示文本的段落，跳过虚拟分隔符。
fn selected_paragraphs(
    offsets: &DocumentOffsets,
    range: TextRange,
) -> impl Iterator<Item = (usize, TextRange)> + '_ {
    let first = offsets.paragraph_at(range.start());
    let last = offsets.paragraph_at(range.end());
    (first..=last).filter_map(move |index| {
        let start = offsets.start(index);
        let left = (range.start() - start).max(0);
        let right = (range.end() - start).min(offsets.length(index).value());
        (left < right).then(|| {
            (
                index,
                TextRange::new(ScalarOffset::new(left), ScalarOffset::new(right)),
            )
        })
    })
}

impl RichDocument {
    /// 普通文本或空段落中的折叠光标没有样式目标。
    pub fn text_style_target_range(&self, range: TextRange) -> Option<TextRange> {
        self.target_range(&DocumentOffsets::new(&self.paragraphs), range, None)
    }

    /// 折叠光标优先命中同类最内层范围，否则取当前位置较短的局部样式或语义范围。
    pub fn scope_target_range(&self, range: TextRange, key: ScopeKey) -> Option<TextRange> {
        self.target_range(&DocumentOffsets::new(&self.paragraphs), range, Some(key))
    }

    pub(super) fn target_range(
        &self,
        offsets: &DocumentOffsets,
        range: TextRange,
        key: Option<ScopeKey>,
    ) -> Option<TextRange> {
        let left = range.start().clamp(ScalarOffset::ZERO, offsets.total());
        let right = range.end().clamp(ScalarOffset::ZERO, offsets.total());
        if range.is_empty() {
            let (index, position) = offsets.locate(left);
            let paragraph = self.paragraphs.get(index)?;
            let contains = |r: TextRange| r.start() <= position && position < r.end();
            let innermost = |key: Option<ScopeKey>| {
                paragraph
                    .spans
                    .iter()
                    .filter(|span| {
                        contains(span.range) && key.is_none_or(|k| ScopeKey::of(&span.kind) == k)
                    })
                    .min_by_key(|span| (span.range.length(), Reverse(span.order)))
            };
            let local = if let Some(span) = key.and_then(|k| innermost(Some(k))) {
                span.range
            } else {
                let inherited = match innermost(Some(ScopeKey::InlineCode)).map(|span| &span.kind) {
                    Some(InlineScopeKind::InlineCode(code)) => &code.text_style,
                    _ => &self.initial_text_style,
                };
                let runs = &paragraph.style_runs;
                let run = runs
                    .get(runs.partition_point(|run| run.range.end() <= position))
                    .filter(|run| contains(run.range) && &run.style != inherited)
                    .map(|run| run.range);
                run.into_iter()
                    .chain(innermost(None).map(|span| span.range))
                    .min_by_key(|r| r.length())?
            };
            return Some(TextRange::new(
                offsets.to_document(index, local.start()),
                offsets.to_document(index, local.end()),
            ));
        }
        let mut start = left.min(right);
        let mut end = left.max(right);
        selected_paragraphs(offsets, TextRange::new(start, end)).next()?;
        // 对象替代文本不可拆分。只有选区首尾可能落在对象内部。
        for (edge, is_start) in [(&mut start, true), (&mut end, false)] {
            let (index, local) = offsets.locate(*edge);
            let objects = &self.paragraphs[index].objects;
            if let Some(object) =
                objects.get(objects.partition_point(|obj| obj.range.end() <= local))
                && object.range.start() < local
            {
                let boundary = if is_start {
                    object.range.start()
                } else {
                    object.range.end()
                };
                *edge = offsets.to_document(index, boundary);
            }
        }
        Some(TextRange::new(start, end))
    }

    pub fn text_style_state(
        &self,
        range: TextRange,
        predicate: impl Fn(&TextStyle) -> bool,
    ) -> StyleState {
        self.text_style_state_with_offsets(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            predicate,
        )
    }

    pub(super) fn text_style_state_with_offsets(
        &self,
        offsets: &DocumentOffsets,
        range: TextRange,
        predicate: impl Fn(&TextStyle) -> bool,
    ) -> StyleState {
        match self.text_style_value_state_with_offsets(offsets, range, predicate) {
            StyleValueState::Disabled => StyleState::Disabled,
            StyleValueState::Active(true) => StyleState::Active,
            StyleValueState::Active(false) | StyleValueState::Inactive => StyleState::Inactive,
            StyleValueState::Mixed => StyleState::Mixed,
        }
    }

    pub fn text_style_value_state<T: PartialEq>(
        &self,
        range: TextRange,
        extract: impl Fn(&TextStyle) -> T,
    ) -> StyleValueState<T> {
        self.text_style_value_state_with_offsets(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            extract,
        )
    }

    pub(super) fn text_style_value_state_with_offsets<T: PartialEq>(
        &self,
        offsets: &DocumentOffsets,
        range: TextRange,
        extract: impl Fn(&TextStyle) -> T,
    ) -> StyleValueState<T> {
        let Some(target) = self.target_range(offsets, range, None) else {
            return StyleValueState::Disabled;
        };
        let mut first = None;
        for (index, local) in selected_paragraphs(offsets, target) {
            let mut mixed = false;
            visit_styles(
                &self.paragraphs[index],
                &self.initial_text_style,
                local,
                |_, style, _| {
                    if !mixed {
                        let value = extract(style);
                        if let Some(previous) = &first {
                            mixed = previous != &value;
                        } else {
                            first = Some(value);
                        }
                    }
                },
            );
            if mixed {
                return StyleValueState::Mixed;
            }
        }
        first.map_or(StyleValueState::Disabled, StyleValueState::Active)
    }

    pub fn scope_state(&self, range: TextRange, key: ScopeKey) -> StyleState {
        self.scope_state_with_offsets(&DocumentOffsets::new(&self.paragraphs), range, key)
    }

    pub(super) fn scope_state_with_offsets(
        &self,
        offsets: &DocumentOffsets,
        range: TextRange,
        key: ScopeKey,
    ) -> StyleState {
        match self.scope_value_state_with_offsets(offsets, range, key, |_| ()) {
            StyleValueState::Disabled => StyleState::Disabled,
            StyleValueState::Inactive => StyleState::Inactive,
            StyleValueState::Active(()) => StyleState::Active,
            StyleValueState::Mixed => StyleState::Mixed,
        }
    }

    pub fn scope_value_state<T: PartialEq>(
        &self,
        range: TextRange,
        key: ScopeKey,
        extract: impl Fn(&InlineScopeKind) -> T,
    ) -> StyleValueState<T> {
        self.scope_value_state_with_offsets(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            key,
            extract,
        )
    }

    pub(super) fn scope_value_state_with_offsets<T: PartialEq>(
        &self,
        offsets: &DocumentOffsets,
        range: TextRange,
        key: ScopeKey,
        extract: impl Fn(&InlineScopeKind) -> T,
    ) -> StyleValueState<T> {
        let Some(target) = self.target_range(offsets, range, Some(key)) else {
            return StyleValueState::Disabled;
        };
        let mut first = None;
        let mut gap = false;
        for (index, local) in selected_paragraphs(offsets, target) {
            let mut cursor = local.start();
            for span in &self.paragraphs[index].spans {
                if span.range.start() >= local.end() {
                    break;
                }
                if span.range.end() <= local.start() || ScopeKey::of(&span.kind) != key {
                    continue;
                }
                if gap || cursor < span.range.start() {
                    return StyleValueState::Mixed;
                }
                let value = extract(&span.kind);
                if let Some(previous) = &first {
                    if previous != &value {
                        return StyleValueState::Mixed;
                    }
                } else {
                    first = Some(value);
                }
                cursor = cursor.max(span.range.end());
            }
            gap |= cursor < local.end();
            if gap && first.is_some() {
                return StyleValueState::Mixed;
            }
        }
        first.map_or(StyleValueState::Inactive, StyleValueState::Active)
    }

    /// 判断目标范围是否包含局部文字样式或语义范围。
    pub fn has_local_formatting(&self, range: TextRange) -> bool {
        self.has_local_formatting_with_offsets(&DocumentOffsets::new(&self.paragraphs), range)
    }

    pub(super) fn has_local_formatting_with_offsets(
        &self,
        offsets: &DocumentOffsets,
        range: TextRange,
    ) -> bool {
        let Some(target) = self.target_range(offsets, range, None) else {
            return false;
        };
        selected_paragraphs(offsets, target).any(|(index, local)| {
            let paragraph = &self.paragraphs[index];
            let overlaps = |r: TextRange| r.start() < local.end() && local.start() < r.end();
            // 未命中任何范围时，继承样式只能是文档初始样式。
            paragraph.spans.iter().any(|span| overlaps(span.range))
                || paragraph
                    .style_runs
                    .iter()
                    .any(|run| overlaps(run.range) && run.style != self.initial_text_style)
        })
    }

    /// 变换选区内的有效样式，返回实际修改的段落下标。
    pub fn update_text_style_range(
        &mut self,
        range: TextRange,
        mut update: impl FnMut(&mut TextStyle),
    ) -> Vec<usize> {
        self.transform_text_style_range(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            |style, _| update(style),
        )
    }

    /// 清除指定字段的局部覆盖，恢复继承值。
    pub fn clear_text_style_field_range(
        &mut self,
        range: TextRange,
        field: TextStyleField,
    ) -> Vec<usize> {
        self.transform_text_style_range(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            |style, inherited| {
                field.restore(style, inherited);
            },
        )
    }

    /// 清除全部局部文字样式，保留语义范围。
    pub fn clear_text_style_range(&mut self, range: TextRange) -> Vec<usize> {
        self.transform_text_style_range(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            TextStyle::clone_from,
        )
    }

    pub(super) fn transform_text_style_range(
        &mut self,
        offsets: &DocumentOffsets,
        range: TextRange,
        mut transform: impl FnMut(&mut TextStyle, &TextStyle),
    ) -> Vec<usize> {
        let Some(target) = self.target_range(offsets, range, None) else {
            return Vec::new();
        };
        let mut affected = Vec::new();
        for (index, local) in selected_paragraphs(offsets, target) {
            let paragraph = &mut self.paragraphs[index];
            let mut changed = false;
            let mut runs = Vec::with_capacity(paragraph.style_runs.len());
            // 选区两端也作为分界点，一次遍历完成变换、去除继承值和合并相邻片段。
            let full = TextRange::new(ScalarOffset::ZERO, offsets.length(index));
            visit_styles(
                paragraph,
                &self.initial_text_style,
                full,
                |segment, style, inherited| {
                    let mut start = segment.start();
                    let end = segment.end();
                    for boundary in [local.start(), local.end(), end] {
                        let next = boundary.min(end);
                        if next <= start {
                            continue;
                        }
                        let range = TextRange::new(start, next);
                        if local.start() <= start && start < local.end() {
                            let mut updated = style.clone();
                            transform(&mut updated, inherited);
                            changed |= &updated != style;
                            if &updated != inherited {
                                push_style_run(
                                    &mut runs,
                                    RichStyleRun {
                                        range,
                                        style: updated,
                                    },
                                );
                            }
                        } else if style != inherited {
                            push_style_run(
                                &mut runs,
                                RichStyleRun {
                                    range,
                                    style: style.clone(),
                                },
                            );
                        }
                        start = next;
                    }
                },
            );
            if changed {
                paragraph.style_runs = runs;
                affected.push(index);
            }
        }
        affected
    }

    /// 添加或替换指定类别的范围语义。
    pub fn set_scope_range(&mut self, range: TextRange, kind: InlineScopeKind) -> Vec<usize> {
        self.mutate_scope_range(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            Some(ScopeKey::of(&kind)),
            Some(&kind),
        )
    }

    /// 移除指定类别的范围语义，保留选区外的片段。
    pub fn remove_scope_range(&mut self, range: TextRange, key: ScopeKey) -> Vec<usize> {
        self.mutate_scope_range(
            &DocumentOffsets::new(&self.paragraphs),
            range,
            Some(key),
            None,
        )
    }

    /// 清除范围内全部范围语义，保留行内对象。
    pub fn clear_scope_range(&mut self, range: TextRange) -> Vec<usize> {
        self.mutate_scope_range(&DocumentOffsets::new(&self.paragraphs), range, None, None)
    }

    pub(super) fn mutate_scope_range(
        &mut self,
        offsets: &DocumentOffsets,
        range: TextRange,
        key: Option<ScopeKey>,
        kind: Option<&InlineScopeKind>,
    ) -> Vec<usize> {
        let Some(target) = self.target_range(offsets, range, key) else {
            return Vec::new();
        };
        let mut affected = Vec::new();
        let mut order = None;
        for (index, local) in selected_paragraphs(offsets, target) {
            let paragraph = &self.paragraphs[index];
            let overlaps = |r: TextRange| r.start() < local.end() && local.start() < r.end();
            // tiqian 的注音内部无法投影行内对象，不能让样式命令隐藏已有对象。
            if matches!(kind, Some(InlineScopeKind::Ruby(_)))
                && paragraph.objects.iter().any(|obj| overlaps(obj.range))
            {
                continue;
            }
            let mut matching = paragraph.spans.iter().filter(|span| {
                overlaps(span.range) && key.is_none_or(|k| ScopeKey::of(&span.kind) == k)
            });
            match (matching.next(), kind) {
                (None, None) => continue,
                (Some(span), Some(value))
                    if span.range == local && &span.kind == value && matching.next().is_none() =>
                {
                    continue;
                }
                _ => {}
            }
            // 只在首次实际添加时分配一次文档级顺序，跨段片段共享该值。
            let new_span = kind.map(|kind| RichSpan {
                range: local,
                kind: kind.clone(),
                order: *order.get_or_insert_with(|| {
                    self.paragraphs
                        .iter()
                        .flat_map(|paragraph| &paragraph.spans)
                        .map(|span| span.order)
                        .max()
                        .map_or(0, |n| n.saturating_add(1))
                }),
            });
            // 裁剪外层范围后，原先被包含的子范围可能与左右残段交叉。
            // 记录两侧最外端，避免把覆盖整个原范围的祖先也拆开。
            let mut left_limit = local.start();
            let mut right_limit = local.end();
            if let Some(key) = key {
                for span in &paragraph.spans {
                    if ScopeKey::of(&span.kind) == key && overlaps(span.range) {
                        left_limit = left_limit.min(span.range.start());
                        right_limit = right_limit.max(span.range.end());
                    }
                }
            }
            let spans = &mut self.paragraphs[index].spans;
            let mut result = Vec::with_capacity(spans.len() + 1);
            for mut span in spans.drain(..) {
                let start = span.range.start();
                let end = span.range.end();
                if !overlaps(span.range) {
                    result.push(span);
                    continue;
                }
                if key.is_none_or(|k| ScopeKey::of(&span.kind) == k) {
                    if start < local.start() {
                        result.push(RichSpan {
                            range: TextRange::new(start, local.start()),
                            ..span.clone()
                        });
                    }
                    if local.end() < end {
                        span.range = TextRange::new(local.end(), end);
                        result.push(span);
                    }
                    continue;
                }
                // 与新增范围或裁剪后的左右残段严格交叉时才拆分。共享端点无需拆分。
                if start < local.start()
                    && (left_limit < start || (kind.is_some() && end < local.end()))
                {
                    result.push(RichSpan {
                        range: TextRange::new(start, local.start()),
                        ..span.clone()
                    });
                    span.range = TextRange::new(local.start(), end);
                }
                if local.end() < end
                    && (end < right_limit || (kind.is_some() && local.start() < start))
                {
                    result.push(RichSpan {
                        range: TextRange::new(span.range.start(), local.end()),
                        ..span.clone()
                    });
                    span.range = TextRange::new(local.end(), end);
                }
                result.push(span);
            }
            result.extend(new_span);
            sort_spans(&mut result);
            *spans = result;
            affected.push(index);
        }
        affected
    }
}

/// 按样式 run 与行内代码边界依次访问有效样式。普通段落直接遍历有序 run。
fn visit_styles(
    paragraph: &RichParagraph,
    initial: &TextStyle,
    local: TextRange,
    mut visit: impl FnMut(TextRange, &TextStyle, &TextStyle),
) {
    let mut codes: Vec<_> = paragraph
        .spans
        .iter()
        .filter_map(|span| {
            if let InlineScopeKind::InlineCode(code) = &span.kind
                && span.range.start() < local.end()
                && local.start() < span.range.end()
            {
                Some((span.range, span.order, &code.text_style))
            } else {
                None
            }
        })
        .collect();
    codes.sort_unstable_by_key(|(r, order, _)| (r.start(), Reverse(r.end()), *order));
    let mut codes = codes.into_iter().peekable();
    let mut active = Vec::new();
    let runs = &paragraph.style_runs;
    let mut cursor = local.start();
    let mut index = runs.partition_point(|run| run.range.end() <= cursor);
    while cursor < local.end() {
        while active.last().is_some_and(|(end, _)| *end <= cursor) {
            active.pop();
        }
        while let Some((range, _, style)) = codes.next_if(|(r, _, _)| r.start() <= cursor) {
            active.push((range.end(), style));
        }
        let mut next = local.end();
        if let Some((range, _, _)) = codes.peek() {
            next = next.min(range.start());
        }
        let mut inherited = initial;
        if let Some(&(end, style)) = active.last() {
            next = next.min(end);
            inherited = style;
        }
        let mut style = inherited;
        if let Some(run) = runs.get(index) {
            if run.range.start() > cursor {
                next = next.min(run.range.start());
            } else {
                style = &run.style;
                next = next.min(run.range.end());
                if next == run.range.end() {
                    index += 1;
                }
            }
        }
        visit(TextRange::new(cursor, next), style, inherited);
        cursor = next;
    }
}
