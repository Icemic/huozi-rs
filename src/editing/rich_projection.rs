use core::cmp::Reverse;

use tiqian::api::{InlineObjectMetrics, ParagraphBuilder};
use tiqian::core::geometry::{LayoutConstraints, ScalarOffset, TextRange};
use tiqian::core::text_model::InlineObjectBoundaryAdjustment;

use crate::layout::LayoutStyle;
use crate::layout::tiqian_input::{
    HuoziSourceMap, HuoziTiqianInput, paragraph_style, tiqian_paints, tiqian_text_style,
    tiqian_text_style_override, with_inline_scope,
};
use crate::parser::{InlineObjectBoundary, InlineScopeKind, TextStyle};

use super::rich_document::{RichInlineObject, RichParagraph, RichSpan, RichStyleRun};

/// 把扁平富文本段落投影为 tiqian 布局输入。
///
/// `max_height` 是该段可用的文档高度；`continuity_base` 是本段起可用的连续范围身份起点。
pub(crate) fn project_paragraph(
    paragraph: &RichParagraph,
    layout_style: &LayoutStyle,
    initial_text_style: &TextStyle,
    max_height: f32,
    continuity_base: u32,
) -> HuoziTiqianInput {
    let max_width = layout_style
        .box_width
        .map_or(f32::INFINITY, |width| width as f32);
    let constraints = match layout_style.box_height {
        Some(_) => LayoutConstraints::with_max_height(max_width, max_height),
        None => LayoutConstraints::with_defaults(max_width),
    };
    let mut builder = ParagraphBuilder::new(constraints);
    builder
        .text_style(tiqian_text_style(initial_text_style))
        .paragraph_style(paragraph_style(
            layout_style,
            initial_text_style,
            &paragraph.paragraph_style,
        ));

    let text_len = paragraph.scalar_len().value();
    let data = ProjectionData::new(paragraph, text_len);
    let mut state = ProjectionState::new(&paragraph.text);
    let mut continuity = continuity_base;
    emit_children(
        &mut builder,
        &data,
        &mut state,
        &data.roots,
        ScalarOffset::ZERO,
        ScalarOffset::new(text_len),
        false,
        initial_text_style,
        &mut continuity,
    );

    HuoziTiqianInput {
        layout_input: builder
            .build()
            .expect("Huozi 富文本投影不会留下未关闭的 tiqian builder scope"),
        source_map: HuoziSourceMap {
            entries: Vec::new(),
        },
        continuity,
    }
}

struct ResolvedStyleRun<'a> {
    run: &'a RichStyleRun,
    range: TextRange,
}

pub(super) struct ResolvedSpan<'a> {
    pub(super) span: &'a RichSpan,
    pub(super) range: TextRange,
}

struct ResolvedObject<'a> {
    object: &'a RichInlineObject,
    range: TextRange,
}

/// 布局与标记写回共享范围裁剪、嵌套关系与文本遍历规则。
pub(super) struct ProjectionData<'a> {
    paragraph: &'a RichParagraph,
    style_runs: Vec<ResolvedStyleRun<'a>>,
    pub(super) spans: Vec<ResolvedSpan<'a>>,
    pub(super) children: Vec<Vec<usize>>,
    pub(super) roots: Vec<usize>,
    objects: Vec<ResolvedObject<'a>>,
}

impl<'a> ProjectionData<'a> {
    pub(super) fn new(paragraph: &'a RichParagraph, text_len: i32) -> Self {
        let mut style_runs: Vec<_> = paragraph
            .style_runs
            .iter()
            .filter_map(|run| {
                let range = clamp_range(run.range, text_len);
                (!range.is_empty()).then_some(ResolvedStyleRun { run, range })
            })
            .collect();
        style_runs.sort_by_key(|run| (run.range.start(), run.range.end()));

        let mut objects: Vec<_> = paragraph
            .objects
            .iter()
            .filter_map(|object| {
                let range = clamp_range(object.range, text_len);
                (!range.is_empty()).then_some(ResolvedObject { object, range })
            })
            .collect();
        objects.sort_by_key(|object| (object.range.start(), object.range.end()));

        let mut spans: Vec<_> = paragraph
            .spans
            .iter()
            .filter_map(|span| {
                let range = clamp_range(span.range, text_len);
                (!range.is_empty()).then_some(ResolvedSpan { span, range })
            })
            .collect();
        spans.sort_by_key(|span| {
            (
                span.range.start(),
                Reverse(span.range.end()),
                span.span.order,
            )
        });

        let mut children = vec![Vec::new(); spans.len()];
        let mut roots = Vec::new();
        let mut stack: Vec<usize> = Vec::new();
        for index in 0..spans.len() {
            while let Some(&top) = stack.last()
                && spans[top].range.end() <= spans[index].range.start()
            {
                stack.pop();
            }
            match stack.last().copied() {
                Some(top) if spans[index].range.end() <= spans[top].range.end() => {
                    children[top].push(index);
                    stack.push(index);
                }
                Some(_) => {
                    log::warn!("crossing rich-text span ignored during projection");
                }
                None => {
                    roots.push(index);
                    stack.push(index);
                }
            }
        }

        Self {
            paragraph,
            style_runs,
            spans,
            children,
            roots,
            objects,
        }
    }
}

struct ScalarByteCursor<'a> {
    text: &'a str,
    scalar: i32,
    byte: usize,
}

impl<'a> ScalarByteCursor<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            scalar: 0,
            byte: 0,
        }
    }

    fn byte_index(&mut self, offset: ScalarOffset) -> usize {
        let target = offset.value().max(0);
        while self.scalar < target {
            let Some(ch) = self.text[self.byte..].chars().next() else {
                break;
            };
            self.byte += ch.len_utf8();
            self.scalar += 1;
        }
        if target < self.scalar {
            return self
                .text
                .char_indices()
                .nth(target as usize)
                .map_or(self.text.len(), |(index, _)| index);
        }
        self.byte
    }
}

pub(super) struct ProjectionState<'a> {
    byte_cursor: ScalarByteCursor<'a>,
    style_cursor: usize,
    object_cursor: usize,
}

impl<'a> ProjectionState<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            byte_cursor: ScalarByteCursor::new(text),
            style_cursor: 0,
            object_cursor: 0,
        }
    }
}

fn emit_children(
    builder: &mut ParagraphBuilder,
    data: &ProjectionData<'_>,
    state: &mut ProjectionState<'_>,
    children: &[usize],
    region_start: ScalarOffset,
    region_end: ScalarOffset,
    inside_ruby: bool,
    inherited_style: &TextStyle,
    continuity: &mut u32,
) {
    let mut cursor = region_start;
    for &index in children {
        let span = &data.spans[index];
        let span_start = span.range.start().min(region_end).max(cursor);
        emit_region(
            builder,
            data,
            state,
            cursor,
            span_start,
            inside_ruby,
            inherited_style,
        );
        let span_end = span.range.end().min(region_end).max(span_start);
        emit_scope(
            builder,
            data,
            state,
            index,
            inside_ruby,
            inherited_style,
            continuity,
        );
        cursor = span_end;
    }
    emit_region(
        builder,
        data,
        state,
        cursor,
        region_end,
        inside_ruby,
        inherited_style,
    );
}

fn emit_scope(
    builder: &mut ParagraphBuilder,
    data: &ProjectionData<'_>,
    state: &mut ProjectionState<'_>,
    index: usize,
    inside_ruby: bool,
    inherited_style: &TextStyle,
    continuity: &mut u32,
) {
    let resolved = &data.spans[index];
    let span = resolved.span;
    let range = resolved.range;
    let children = &data.children[index];
    let child_inherited_style = match &span.kind {
        InlineScopeKind::InlineCode(style) => &style.text_style,
        _ => inherited_style,
    };
    with_inline_scope(
        builder,
        &span.kind,
        inside_ruby,
        continuity,
        &mut |builder, continuity, child_inside_ruby| {
            emit_children(
                builder,
                data,
                state,
                children,
                range.start(),
                range.end(),
                child_inside_ruby,
                child_inherited_style,
                continuity,
            );
        },
    );
}

fn emit_region(
    builder: &mut ParagraphBuilder,
    data: &ProjectionData<'_>,
    state: &mut ProjectionState<'_>,
    start: ScalarOffset,
    end: ScalarOffset,
    inside_ruby: bool,
    inherited_style: &TextStyle,
) {
    visit_region(data, state, start, end, |text, style, object| {
        if let Some(object) = object {
            if inside_ruby {
                log::warn!("inline object inside ruby ignored");
            } else {
                push_inline_object(builder, object, text);
            }
        } else {
            let style = style.unwrap_or(inherited_style);
            let text_style = tiqian_text_style_override(style);
            let paints = tiqian_paints(style);
            builder.with_text_style(text_style, |builder| {
                builder.with_paints(&paints, |builder| builder.push(text));
            });
        }
    });
}

/// 连续访问当前范围内的文字与对象。样式缺省值由调用方按所在范围决定。
pub(super) fn visit_region(
    data: &ProjectionData<'_>,
    state: &mut ProjectionState<'_>,
    start: ScalarOffset,
    end: ScalarOffset,
    mut visit: impl FnMut(&str, Option<&TextStyle>, Option<&RichInlineObject>),
) {
    let mut position = start;
    while position < end {
        while let Some(object) = data.objects.get(state.object_cursor)
            && object.range.end() <= position
        {
            state.object_cursor += 1;
        }
        if let Some(object) = data.objects.get(state.object_cursor) {
            if object.range.start() == position && object.range.end() <= end {
                let start_byte = state.byte_cursor.byte_index(position);
                let end_byte = state.byte_cursor.byte_index(object.range.end());
                visit(
                    &data.paragraph.text[start_byte..end_byte],
                    None,
                    Some(object.object),
                );
                position = object.range.end();
                state.object_cursor += 1;
                continue;
            }
            if object.range.start() <= position {
                // 非法边界退化为普通文字，仍保留替代文本和后续偏移。
                log::warn!("inline object crosses rich-text projection boundary; preserving text");
                state.object_cursor += 1;
                continue;
            }
        }

        while let Some(run) = data.style_runs.get(state.style_cursor)
            && run.range.end() <= position
        {
            state.style_cursor += 1;
        }
        let mut next = end;
        let mut active_style: Option<&TextStyle> = None;
        if let Some(run) = data.style_runs.get(state.style_cursor) {
            if run.range.start() <= position && position < run.range.end() {
                active_style = Some(&run.run.style);
                next = next.min(run.range.end());
            } else if run.range.start() > position {
                next = next.min(run.range.start());
            }
        }
        if let Some(object) = data.objects.get(state.object_cursor)
            && object.range.start() > position
        {
            next = next.min(object.range.start());
        }
        if next <= position {
            next = end;
        }

        let start_byte = state.byte_cursor.byte_index(position);
        let end_byte = state.byte_cursor.byte_index(next);
        visit(
            &data.paragraph.text[start_byte..end_byte],
            active_style,
            None,
        );
        position = next;
    }
}

fn push_inline_object(builder: &mut ParagraphBuilder, object: &RichInlineObject, alt: &str) {
    let metrics = InlineObjectMetrics::builder(object.width, object.ascent, object.descent)
        .leading_boundary(boundary_adjustment(object.leading_boundary))
        .trailing_boundary(boundary_adjustment(object.trailing_boundary))
        .build();
    if builder
        .inline_object(object.id.clone(), alt, metrics)
        .is_err()
    {
        log::warn!("inline object ignored by tiqian builder");
    }
}

fn boundary_adjustment(boundary: InlineObjectBoundary) -> InlineObjectBoundaryAdjustment {
    match boundary {
        InlineObjectBoundary::Fixed => InlineObjectBoundaryAdjustment::FIXED,
    }
}

fn clamp_range(range: TextRange, text_len: i32) -> TextRange {
    let start = range.start().value().clamp(0, text_len);
    let end = range.end().value().clamp(0, text_len);
    TextRange::new(ScalarOffset::new(start), ScalarOffset::new(end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::RichDocument;
    use crate::layout::tiqian_input::HuoziTiqianInputAdapter;
    use crate::layout::tiqian_output::HuoziTiqianOutputAdapter;
    use crate::layout::{ColorSpace, FirstLineIndent};
    use crate::parser::{Segment, TextStyle};
    use crate::{FontSource, Huozi};

    const TEST_FONT: &[u8] = include_bytes!("../../resources/fonts/SourceHanSansSC-VF.otf");

    const SAMPLE: &str = "甲[background color=\"#FFF3BF\" paddingX=2 paddingY=1 radius=3]背[underline color=\"#1677FF\" pattern=dashed]下[/underline][/background][lineThrough color=\"#666\"]删[/lineThrough][ruby text=\"tí\"]提[/ruby][bopomofo text=\"ㄑㄧㄢˋ\"]椠[/bopomofo][emphasis]重[/emphasis][mourning]亡[/mourning][properNoun]专[/properNoun][bookTitle]书[/bookTitle][link id=\"l1\" target=\"https://example.com\"]链[/link][technical]技[/technical][code font=\"monospace\" color=\"#1E1E23\" paddingX=4 paddingY=2 radius=3]码[/code][noAutoSpace]排[/noAutoSpace][box start=2 end=3 spacing=narrow]盒[/box][object id=\"obj\" alt=\"图\" width=16 ascent=12 descent=4 /]尾[br indent=2 lineHeight=36 blockIndent=1 /]第二段[br /][br /]末段";

    #[test]
    fn projection_matches_parsed_layout_for_all_scopes_and_paragraphs() {
        let mut huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
        let initial_style = TextStyle::default();
        let parsed = huozi
            .parse_text(&vec![Segment::dummy(SAMPLE)], &initial_style, None)
            .unwrap();
        let document = RichDocument::from_parsed_text(&parsed, &initial_style);
        assert_eq!(document.paragraphs.len(), parsed.paragraphs.len());
        assert_eq!(document.paragraphs.len(), 4);
        assert_eq!(document.paragraphs[2].text, "");
        let layout_style = LayoutStyle {
            box_width: Some(220.0),
            line_height: 1.4,
            indent: FirstLineIndent::Fixed(1.0),
            ..LayoutStyle::default()
        };

        let mut non_empty = 0;
        for index in 0..parsed.paragraphs.len() {
            let direct_input = HuoziTiqianInputAdapter::adapt_paragraph(
                &parsed.paragraphs[index],
                &layout_style,
                &initial_style,
                f32::INFINITY,
                0,
                0,
            );
            let direct_result = huozi.layout_engine_mut().layout(direct_input.layout_input);
            let projected_input = project_paragraph(
                &document.paragraphs[index],
                &layout_style,
                &initial_style,
                f32::INFINITY,
                0,
            );
            let projected_result = huozi
                .layout_engine_mut()
                .layout(projected_input.layout_input);

            assert_eq!(
                direct_result.size, projected_result.size,
                "paragraph {index} size"
            );
            assert_eq!(
                direct_result.lines, projected_result.lines,
                "paragraph {index} lines"
            );
            assert_eq!(
                direct_result.clusters, projected_result.clusters,
                "paragraph {index} clusters"
            );
            assert_eq!(
                direct_result.glyph_runs, projected_result.glyph_runs,
                "paragraph {index} glyph_runs"
            );
            assert_eq!(
                direct_result.layout.empty_line, projected_result.layout.empty_line,
                "paragraph {index} empty line"
            );
            if direct_result.lines.is_empty() {
                assert_eq!(document.paragraphs[index].text, "");
                continue;
            }
            non_empty += 1;

            let direct_output = HuoziTiqianOutputAdapter::adapt(
                &mut huozi,
                &direct_result,
                None,
                &[],
                &ColorSpace::SRGB,
                0,
                0.0,
                f32::INFINITY,
            );
            let projected_output = HuoziTiqianOutputAdapter::adapt(
                &mut huozi,
                &projected_result,
                None,
                &[],
                &ColorSpace::SRGB,
                0,
                0.0,
                f32::INFINITY,
            );
            assert_eq!(direct_output.width, projected_output.width);
            assert_eq!(direct_output.height, projected_output.height);
            assert_eq!(direct_output.visual_lines, projected_output.visual_lines);
            assert_eq!(direct_output.interactions, projected_output.interactions);
            assert_eq!(
                format!("{:?}", direct_output.glyphs),
                format!("{:?}", projected_output.glyphs),
                "paragraph {index} glyph output"
            );
        }
        assert_eq!(non_empty, 3);
    }

    #[test]
    fn projection_ignores_crossing_spans_and_keeps_disjoint_content() {
        let mut huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
        let initial_style = TextStyle::default();
        let mut paragraph = RichParagraph {
            text: "abcd".to_string(),
            ..RichParagraph::default()
        };
        paragraph.spans.push(RichSpan {
            range: TextRange::new(ScalarOffset::new(0), ScalarOffset::new(3)),
            kind: crate::parser::InlineScopeKind::Technical,
            order: 1,
        });
        paragraph.spans.push(RichSpan {
            range: TextRange::new(ScalarOffset::new(1), ScalarOffset::new(4)),
            kind: crate::parser::InlineScopeKind::AutoSpaceSuppressed,
            order: 0,
        });
        let input = project_paragraph(
            &paragraph,
            &LayoutStyle::default(),
            &initial_style,
            f32::INFINITY,
            0,
        );
        let result = huozi.layout_engine_mut().layout(input.layout_input);
        assert_eq!(result.input.content.text.as_str(), "abcd");
        assert_eq!(
            result.input.content.auto_space_suppressed_ranges,
            vec![TextRange::new(ScalarOffset::new(0), ScalarOffset::new(3))]
        );
    }
}
