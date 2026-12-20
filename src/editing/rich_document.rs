use tiqian::core::geometry::{ScalarOffset, TextRange};

use crate::parser::{
    InlineNode, InlineObjectBoundary, InlineScopeKind, ParagraphStyleOverride, ParsedText, TextStyle,
};

/// 可编辑的富文本文档模型。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RichDocument {
    pub initial_text_style: TextStyle,
    pub paragraphs: Vec<RichParagraph>,
}

impl RichDocument {
    pub fn new(initial_text_style: TextStyle) -> Self {
        Self {
            initial_text_style,
            paragraphs: vec![RichParagraph::default()],
        }
    }

    /// 把标签解析结果展开为扁平范围模型。
    ///
    /// 显示文本只包含可见字符与行内对象的替代文本；原始标签偏移与 `SourceRange` 不再保留。
    pub fn from_parsed_text(parsed: &ParsedText, initial_text_style: &TextStyle) -> Self {
        let mut order = 0_u64;
        let paragraphs = parsed
            .paragraphs
            .iter()
            .map(|parsed_paragraph| {
                let mut paragraph = RichParagraph {
                    paragraph_style: parsed_paragraph.paragraph_style.clone(),
                    ..RichParagraph::default()
                };
                let mut offset = 0_i32;
                lower_nodes(&parsed_paragraph.nodes, &mut paragraph, &mut offset, &mut order);
                sort_spans(&mut paragraph.spans);
                paragraph
            })
            .collect();
        Self {
            initial_text_style: initial_text_style.clone(),
            paragraphs,
        }
    }

    /// 替换指定段落中的一个显示文本范围。
    pub fn replace_range(
        &mut self,
        paragraph_index: usize,
        range: TextRange,
        replacement: &str,
    ) -> TextRange {
        let Some(paragraph) = self.paragraphs.get_mut(paragraph_index) else {
            log::warn!("rich document paragraph index {paragraph_index} out of range");
            return TextRange::new(ScalarOffset::ZERO, ScalarOffset::ZERO);
        };
        paragraph.replace_range(range, replacement)
    }
}

/// 一个逻辑段落的扁平富文本数据。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RichParagraph {
    /// 显示文本；行内对象的替代文本也包含在内。
    pub text: String,
    pub paragraph_style: ParagraphStyleOverride,
    /// 非重叠、按范围起点排序的字符样式；未覆盖部分使用文档初始文字样式。
    pub style_runs: Vec<RichStyleRun>,
    /// 独立范围语义，允许不同类型范围重叠；`order` 记录原始嵌套顺序。
    pub spans: Vec<RichSpan>,
    /// 行内对象；范围指向显示文本中的替代文本。
    pub objects: Vec<RichInlineObject>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RichStyleRun {
    pub range: TextRange,
    pub style: TextStyle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RichSpan {
    pub range: TextRange,
    pub kind: InlineScopeKind,
    pub order: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RichInlineObject {
    pub range: TextRange,
    pub id: Option<String>,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub leading_boundary: InlineObjectBoundary,
    pub trailing_boundary: InlineObjectBoundary,
}

impl RichParagraph {
    pub fn scalar_len(&self) -> ScalarOffset {
        ScalarOffset::new(self.text.chars().count() as i32)
    }

    /// 替换一个显示文本范围，并同步映射样式、范围语义与行内对象。
    ///
    /// 返回替换后新写入文本占据的范围。行内对象按原子单元处理：与替换范围相交的对象整体删除；
    /// 折叠插入位置落在对象内部时移动到对象末尾。
    pub fn replace_range(&mut self, range: TextRange, replacement: &str) -> TextRange {
        let len = self.scalar_len().value();
        let mut start = range.start().value().clamp(0, len);
        let mut end = range.end().value().clamp(0, len);
        if start > end {
            core::mem::swap(&mut start, &mut end);
        }

        if start < end {
            loop {
                let mut expanded = false;
                for object in &self.objects {
                    let object_start = object.range.start().value();
                    let object_end = object.range.end().value();
                    if object_start < end && start < object_end {
                        if object_start < start {
                            start = object_start;
                            expanded = true;
                        }
                        if object_end > end {
                            end = object_end;
                            expanded = true;
                        }
                    }
                }
                if !expanded {
                    break;
                }
            }
        } else {
            let mut position = start;
            loop {
                let next = self
                    .objects
                    .iter()
                    .filter(|object| {
                        object.range.start().value() < position
                            && position < object.range.end().value()
                    })
                    .map(|object| object.range.end().value())
                    .max();
                match next {
                    Some(object_end) if object_end > position => position = object_end,
                    _ => break,
                }
            }
            start = position;
            end = position;
        }

        let replaced = TextRange::new(ScalarOffset::new(start), ScalarOffset::new(end));
        let replace_start = replaced.start().value();
        let replace_end = replaced.end().value();
        let new_len = replacement.chars().count() as i32;
        let delta = new_len - (replace_end - replace_start);
        let source_position = if replace_start < replace_end {
            Some(replace_start)
        } else if len == 0 {
            None
        } else if replace_start > 0 {
            Some(replace_start - 1)
        } else {
            Some(0)
        };

        let start_byte = scalar_to_byte(&self.text, ScalarOffset::new(replace_start));
        let end_byte = scalar_to_byte(&self.text, ScalarOffset::new(replace_end));
        self.text.replace_range(start_byte..end_byte, replacement);

        let runs = core::mem::take(&mut self.style_runs);
        let mut mapped_runs = Vec::with_capacity(runs.len());
        for run in runs {
            let run_start = run.range.start().value();
            let run_end = run.range.end().value();
            let inherit =
                source_position.is_some_and(|position| run_start <= position && position < run_end);
            if let Some(range) = map_range(run.range, replaced, new_len, inherit) {
                mapped_runs.push(RichStyleRun {
                    range,
                    style: run.style,
                });
            }
        }
        self.style_runs = merge_style_runs(mapped_runs);

        let spans = core::mem::take(&mut self.spans);
        let mut mapped_spans = Vec::with_capacity(spans.len());
        for span in spans {
            let span_start = span.range.start().value();
            let span_end = span.range.end().value();
            let inherit =
                source_position.is_some_and(|position| span_start <= position && position < span_end);
            if let Some(range) = map_range(span.range, replaced, new_len, inherit) {
                mapped_spans.push(RichSpan {
                    range,
                    kind: span.kind,
                    order: span.order,
                });
            }
        }
        sort_spans(&mut mapped_spans);
        self.spans = mapped_spans;

        let objects = core::mem::take(&mut self.objects);
        let mut mapped_objects = Vec::with_capacity(objects.len());
        for mut object in objects {
            let object_start = object.range.start().value();
            let object_end = object.range.end().value();
            if object_end <= replace_start {
                mapped_objects.push(object);
            } else if object_start >= replace_end {
                object.range = shift_range(object.range, delta);
                mapped_objects.push(object);
            }
        }
        mapped_objects.sort_by_key(|object| (object.range.start(), object.range.end()));
        self.objects = mapped_objects;

        TextRange::new(
            ScalarOffset::new(replace_start),
            ScalarOffset::new(replace_start + new_len),
        )
    }

    /// 在指定显示偏移处拆分段落。
    ///
    /// 左段保留当前段落样式覆盖；右段继承相同的段落样式覆盖。跨拆分点的样式与范围语义
    /// 在两侧各保留一段；行内对象不会被拆开，偏移落在对象内部时移动到对象末尾。
    pub fn split_at(&mut self, offset: ScalarOffset) -> RichParagraph {
        let len = self.scalar_len().value();
        let mut split = offset.value().clamp(0, len);
        loop {
            let next = self
                .objects
                .iter()
                .filter(|object| {
                    object.range.start().value() < split && split < object.range.end().value()
                })
                .map(|object| object.range.end().value())
                .max();
            match next {
                Some(object_end) if object_end > split => split = object_end,
                _ => break,
            }
        }

        let split_byte = scalar_to_byte(&self.text, ScalarOffset::new(split));
        let right_text = self.text.split_off(split_byte);

        let mut left_runs = Vec::new();
        let mut right_runs = Vec::new();
        for run in self.style_runs.drain(..) {
            let run_start = run.range.start().value();
            let run_end = run.range.end().value();
            let left = (run_start < split).then(|| {
                TextRange::new(
                    ScalarOffset::new(run_start),
                    ScalarOffset::new(run_end.min(split)),
                )
            });
            let right = (run_end > split).then(|| {
                TextRange::new(
                    ScalarOffset::new(run_start.max(split) - split),
                    ScalarOffset::new(run_end - split),
                )
            });
            match (left, right) {
                (Some(left), Some(right)) => {
                    left_runs.push(RichStyleRun {
                        range: left,
                        style: run.style.clone(),
                    });
                    right_runs.push(RichStyleRun {
                        range: right,
                        style: run.style,
                    });
                }
                (Some(left), None) => left_runs.push(RichStyleRun {
                    range: left,
                    style: run.style,
                }),
                (None, Some(right)) => right_runs.push(RichStyleRun {
                    range: right,
                    style: run.style,
                }),
                (None, None) => {}
            }
        }

        let mut left_spans = Vec::new();
        let mut right_spans = Vec::new();
        for span in self.spans.drain(..) {
            let span_start = span.range.start().value();
            let span_end = span.range.end().value();
            let left = (span_start < split).then(|| {
                TextRange::new(
                    ScalarOffset::new(span_start),
                    ScalarOffset::new(span_end.min(split)),
                )
            });
            let right = (span_end > split).then(|| {
                TextRange::new(
                    ScalarOffset::new(span_start.max(split) - split),
                    ScalarOffset::new(span_end - split),
                )
            });
            match (left, right) {
                (Some(left), Some(right)) => {
                    left_spans.push(RichSpan {
                        range: left,
                        kind: span.kind.clone(),
                        order: span.order,
                    });
                    right_spans.push(RichSpan {
                        range: right,
                        kind: span.kind,
                        order: span.order,
                    });
                }
                (Some(left), None) => left_spans.push(RichSpan {
                    range: left,
                    kind: span.kind,
                    order: span.order,
                }),
                (None, Some(right)) => right_spans.push(RichSpan {
                    range: right,
                    kind: span.kind,
                    order: span.order,
                }),
                (None, None) => {}
            }
        }
        sort_spans(&mut left_spans);
        sort_spans(&mut right_spans);

        let mut left_objects = Vec::new();
        let mut right_objects = Vec::new();
        for mut object in self.objects.drain(..) {
            let object_start = object.range.start().value();
            let object_end = object.range.end().value();
            if object_end <= split {
                left_objects.push(object);
            } else if object_start >= split {
                object.range = shift_range(object.range, -split);
                right_objects.push(object);
            } else {
                log::warn!("inline object crosses paragraph split; object ignored");
            }
        }

        self.style_runs = merge_style_runs(left_runs);
        self.spans = left_spans;
        self.objects = left_objects;

        RichParagraph {
            text: right_text,
            paragraph_style: self.paragraph_style.clone(),
            style_runs: merge_style_runs(right_runs),
            spans: right_spans,
            objects: right_objects,
        }
    }

    /// 把后续段落合并到当前段落末尾。
    ///
    /// 保留当前段落的 `ParagraphStyleOverride`；被拆分到两侧的同一范围片段在合并后恢复为单个范围。
    pub fn append(&mut self, other: RichParagraph) {
        let left_len = self.scalar_len().value();
        self.text.push_str(&other.text);

        let mut runs = core::mem::take(&mut self.style_runs);
        for mut run in other.style_runs {
            run.range = shift_range(run.range, left_len);
            runs.push(run);
        }
        self.style_runs = merge_style_runs(runs);

        let mut spans = core::mem::take(&mut self.spans);
        for mut span in other.spans {
            span.range = shift_range(span.range, left_len);
            spans.push(span);
        }
        sort_spans(&mut spans);
        let mut merged_spans: Vec<RichSpan> = Vec::with_capacity(spans.len());
        for span in spans {
            if let Some(last) = merged_spans.last_mut()
                && last.order == span.order
                && last.kind == span.kind
                && last.range.end() == span.range.start()
            {
                last.range = TextRange::new(last.range.start(), span.range.end());
                continue;
            }
            merged_spans.push(span);
        }
        self.spans = merged_spans;

        let mut objects = core::mem::take(&mut self.objects);
        for mut object in other.objects {
            object.range = shift_range(object.range, left_len);
            objects.push(object);
        }
        objects.sort_by_key(|object| (object.range.start(), object.range.end()));
        self.objects = objects;
    }
}

fn lower_nodes(
    nodes: &[InlineNode],
    paragraph: &mut RichParagraph,
    offset: &mut i32,
    order: &mut u64,
) {
    for node in nodes {
        match node {
            InlineNode::Text(run) => {
                let length = run.text.chars().count() as i32;
                let start = *offset;
                paragraph.text.push_str(&run.text);
                *offset += length;
                if length > 0 {
                    push_style_run(
                        &mut paragraph.style_runs,
                        RichStyleRun {
                            range: TextRange::new(
                                ScalarOffset::new(start),
                                ScalarOffset::new(*offset),
                            ),
                            style: run.style.clone(),
                        },
                    );
                }
            }
            InlineNode::Object(object) => {
                let length = object.alt.chars().count() as i32;
                if length == 0 {
                    log::warn!("empty inline object replacement text ignored");
                    continue;
                }
                let start = *offset;
                paragraph.text.push_str(&object.alt);
                *offset += length;
                paragraph.objects.push(RichInlineObject {
                    range: TextRange::new(ScalarOffset::new(start), ScalarOffset::new(*offset)),
                    id: object.id.clone(),
                    width: object.width,
                    ascent: object.ascent,
                    descent: object.descent,
                    leading_boundary: object.leading_boundary,
                    trailing_boundary: object.trailing_boundary,
                });
            }
            InlineNode::Scope { kind, children } => {
                let span_order = *order;
                *order += 1;
                let start = *offset;
                lower_nodes(children, paragraph, offset, order);
                if start < *offset {
                    paragraph.spans.push(RichSpan {
                        range: TextRange::new(ScalarOffset::new(start), ScalarOffset::new(*offset)),
                        kind: kind.clone(),
                        order: span_order,
                    });
                }
            }
        }
    }
}

fn push_style_run(runs: &mut Vec<RichStyleRun>, run: RichStyleRun) {
    if run.range.is_empty() {
        return;
    }
    if let Some(last) = runs.last_mut()
        && last.range.end() == run.range.start()
        && last.style == run.style
    {
        last.range = TextRange::new(last.range.start(), run.range.end());
        return;
    }
    runs.push(run);
}

fn merge_style_runs(runs: Vec<RichStyleRun>) -> Vec<RichStyleRun> {
    let mut sorted: Vec<_> = runs
        .into_iter()
        .filter(|run| !run.range.is_empty())
        .collect();
    sorted.sort_by_key(|run| (run.range.start(), run.range.end()));
    let mut merged: Vec<RichStyleRun> = Vec::with_capacity(sorted.len());
    for run in sorted {
        if let Some(last) = merged.last_mut()
            && last.range.end() == run.range.start()
            && last.style == run.style
        {
            last.range = TextRange::new(last.range.start(), run.range.end());
            continue;
        }
        merged.push(run);
    }
    merged
}

fn sort_spans(spans: &mut Vec<RichSpan>) {
    spans.retain(|span| !span.range.is_empty());
    spans.sort_by_key(|span| (span.range.start(), span.order));
}

fn shift_range(range: TextRange, delta: i32) -> TextRange {
    TextRange::new(
        ScalarOffset::new(range.start().value() + delta),
        ScalarOffset::new(range.end().value() + delta),
    )
}

fn map_range(range: TextRange, replace: TextRange, new_len: i32, inherit: bool) -> Option<TextRange> {
    let start = range.start().value();
    let end = range.end().value();
    let replace_start = replace.start().value();
    let replace_end = replace.end().value();
    let delta = new_len - (replace_end - replace_start);
    let mut mapped_start: Option<i32> = None;
    let mut mapped_end: Option<i32> = None;
    let mut add = |left: i32, right: i32| {
        if left < right {
            mapped_start = Some(mapped_start.map_or(left, |value| value.min(left)));
            mapped_end = Some(mapped_end.map_or(right, |value| value.max(right)));
        }
    };
    if start < replace_start {
        add(start, end.min(replace_start));
    }
    if end > replace_end {
        add(start.max(replace_end) + delta, end + delta);
    }
    if new_len > 0 && inherit {
        add(replace_start, replace_start + new_len);
    }
    mapped_start
        .zip(mapped_end)
        .filter(|(left, right)| left < right)
        .map(|(left, right)| TextRange::new(ScalarOffset::new(left), ScalarOffset::new(right)))
}

fn scalar_to_byte(text: &str, offset: ScalarOffset) -> usize {
    let target = offset.value().max(0) as usize;
    if target == 0 {
        return 0;
    }
    text.char_indices()
        .nth(target)
        .map_or(text.len(), |(index, _)| index)
}
