mod color_space;
mod glyph_span;
mod layout_output;
mod layout_style;
pub(crate) mod tiqian_input;
pub(crate) mod tiqian_output;
mod vertex;

use std::collections::HashMap;

use anyhow::Result;
use tiqian::core::geometry::BlockContinuation;
use tiqian::core::layout_model::LayoutResult;

use crate::Huozi;
use crate::glyph_vertices::UnitVertices;
use crate::parser::{
    ParsedText, Segment, SegmentId, SourceRange, TextRun, TextSpan, TextStyle, lower_elements,
    parse, parse_with,
};

use self::tiqian_input::{HuoziSourceMap, HuoziTiqianInputAdapter, tiqian_paints};
use self::tiqian_output::HuoziTiqianOutputAdapter;

pub use self::color_space::*;
pub use self::glyph_span::*;
pub use self::layout_output::*;
pub use self::layout_style::*;
pub use self::vertex::*;

impl Huozi {
    /// Parse the text into text spans.
    pub fn parse_text(
        &self,
        segments: &Vec<Segment>,
        initial_text_style: &TextStyle,
        style_prefabs: Option<&HashMap<String, TextStyle>>,
    ) -> Result<ParsedText, String> {
        let elements = segments
            .iter()
            .map(|segment| parse(segment))
            .collect::<Result<Vec<Vec<_>>, String>>()?
            .into_iter()
            .flatten()
            .collect();
        Ok(lower_elements(elements, initial_text_style, style_prefabs))
    }

    /// Parse the text with custom open and close tag characters.
    pub fn parse_text_with<const OPEN: char, const CLOSE: char>(
        &self,
        segments: &Vec<Segment>,
        initial_text_style: &TextStyle,
        style_prefabs: Option<&HashMap<String, TextStyle>>,
    ) -> Result<ParsedText, String> {
        let elements = segments
            .iter()
            .map(|segment| parse_with::<OPEN, CLOSE>(segment))
            .collect::<Result<Vec<Vec<_>>, String>>()?
            .into_iter()
            .flatten()
            .collect();
        Ok(lower_elements(elements, initial_text_style, style_prefabs))
    }

    /// Parse the text into text spans, then layout it into glyph vertices.
    pub fn layout_parse(
        &mut self,
        segments: &Vec<Segment>,
        layout_style: &LayoutStyle,
        initial_text_style: &TextStyle,
        color_space: ColorSpace,
        style_prefabs: Option<&HashMap<String, TextStyle>>,
    ) -> Result<RichTextLayoutOutput, String> {
        let text = self.parse_text(segments, initial_text_style, style_prefabs)?;
        Ok(self.layout_parsed_text(layout_style, &text, initial_text_style, color_space))
    }

    /// Parse text with custom tag symbols, then layout it into glyph vertices.
    pub fn layout_parse_with<const OPEN: char, const CLOSE: char>(
        &mut self,
        segments: &Vec<Segment>,
        layout_style: &LayoutStyle,
        initial_text_style: &TextStyle,
        color_space: ColorSpace,
        style_prefabs: Option<&HashMap<String, TextStyle>>,
    ) -> Result<RichTextLayoutOutput, String> {
        let text =
            self.parse_text_with::<OPEN, CLOSE>(segments, initial_text_style, style_prefabs)?;
        Ok(self.layout_parsed_text(layout_style, &text, initial_text_style, color_space))
    }

    /// Layout source segments without interpreting rich-text tags.
    pub fn layout_plain(
        &mut self,
        segments: &Vec<Segment>,
        layout_style: &LayoutStyle,
        initial_text_style: &TextStyle,
        color_space: ColorSpace,
    ) -> Result<RichTextLayoutOutput, String> {
        let text_spans = segments
            .iter()
            .map(|segment| TextSpan {
                span_id: None,
                runs: vec![TextRun {
                    text: segment.content.to_string(),
                    style: initial_text_style.clone(),
                    source_range: SourceRange {
                        segment_id: segment.id.clone(),
                        start: Default::default(),
                        end: crate::parser::ScalarOffset(segment.content.chars().count()),
                    },
                }],
            })
            .collect::<Vec<_>>();
        Ok(self.layout(layout_style, &text_spans, color_space))
    }

    /// Layout text spans through tiqian's shaping and paragraph layout pipeline.
    pub fn layout<T: AsRef<Vec<TextSpan>>>(
        &mut self,
        layout_style: &LayoutStyle,
        text_spans: T,
        color_space: ColorSpace,
    ) -> RichTextLayoutOutput {
        let initial_text_style = text_spans
            .as_ref()
            .first()
            .and_then(|span| span.runs.first())
            .map(|run| run.style.clone())
            .unwrap_or_default();
        let input =
            HuoziTiqianInputAdapter::adapt(text_spans.as_ref(), layout_style, &initial_text_style);
        let mut document = DocumentBuilder::default();
        if input.layout_input.content.text.is_empty() {
            return document.finish();
        }
        if input.layout_input.constraints.max_height() == 0.0 || layout_style.max_lines == Some(0) {
            document.truncated = true;
        } else {
            let result = self.layout_engine.layout(input.layout_input);
            document.append(
                self,
                &result,
                &input.source_map,
                &initial_text_style,
                &color_space,
            );
        }
        document.finish()
    }

    /// 按原始行盒连续取行。只有下一段首行能否放下会改变本段标记时，才延迟提交。
    fn layout_parsed_text(
        &mut self,
        layout_style: &LayoutStyle,
        text: &ParsedText,
        initial_text_style: &TextStyle,
        color_space: ColorSpace,
    ) -> RichTextLayoutOutput {
        let mut document = DocumentBuilder::default();
        let max_height = layout_style.box_height.unwrap_or(f64::INFINITY) as f32;
        let max_rows = layout_style.max_lines.unwrap_or(u32::MAX);
        if max_rows == 0 || max_height <= 0.0 {
            document.truncated = !text.paragraphs.is_empty();
            return document.finish();
        }
        // 输入额度包含暂存段，文档坐标只在提交最终结果时推进。
        let mut rows = 0;
        let mut remaining = max_height;
        let mut continuity = 0;
        let mut pending: Option<(LayoutResult, HuoziSourceMap)> = None;
        for (index, paragraph) in text.paragraphs.iter().enumerate() {
            let following = index + 1 < text.paragraphs.len();
            let mut input = HuoziTiqianInputAdapter::adapt_paragraph(
                paragraph,
                layout_style,
                initial_text_style,
                remaining,
                rows,
                continuity,
            );
            continuity = input.continuity;
            if following {
                input.layout_input.constraints = input
                    .layout_input
                    .constraints
                    .with_block_continuation(BlockContinuation::Following);
            }
            let result = self.layout_engine.layout(input.layout_input);
            let empty = result.layout.empty_line.as_ref();
            let first_fits = result
                .lines
                .first()
                .or(empty)
                .is_some_and(|line| line.bottom <= remaining);
            if let Some((previous, source_map)) = pending.take() {
                if !first_fits {
                    // 先释放探测段，再从前段原输入重排，不能沿用行内截短后的正文。
                    drop(result);
                    drop(input.source_map);
                    let mut original = { previous }.input;
                    original.constraints = original
                        .constraints
                        .with_block_continuation(BlockContinuation::Hidden);
                    let final_result = self.layout_engine.layout(original);
                    document.append(
                        self,
                        &final_result,
                        &source_map,
                        initial_text_style,
                        &color_space,
                    );
                    document.truncated = true;
                    break;
                }
                document.append(
                    self,
                    &previous,
                    &source_map,
                    initial_text_style,
                    &color_space,
                );
            }

            let block = result.input.paragraph_style.block_ellipsis.is_some();
            if !first_fits && block {
                document.truncated = true;
                break;
            }
            // 行内截短不影响后段。空输入没有内容行，由文档把空行盒计作一行。
            let mut stop = result.layout.has_hidden_lines || !first_fits;
            if following && !stop {
                let (count, bottom) = match empty {
                    Some(line) => (1, line.bottom),
                    None => (result.lines.len() as u32, result.size.height),
                };
                rows += count;
                let next_height = max_height - (document.height + bottom);
                stop = rows >= max_rows || bottom >= remaining || next_height <= 0.0;
                remaining = next_height;
                if !stop && block && remaining.is_finite() {
                    pending = Some((result, input.source_map));
                    continue;
                }
            }
            document.append(
                self,
                &result,
                &input.source_map,
                initial_text_style,
                &color_space,
            );
            if stop {
                document.truncated = true;
                break;
            }
        }
        document.finish()
    }
}

/// 把多段 Tiqian 结果组合成一个文档级公开结果。
///
/// 每段独立走 Tiqian；段落自身的坐标加上前面段落的累积高度与视觉行数后进入文档坐标。
#[derive(Default)]
struct DocumentBuilder {
    glyphs: Vec<UnitVertices>,
    glyph_segments: Vec<Option<SegmentId>>,
    interactions: Vec<Interaction>,
    truncated: bool,
    ellipses: Vec<EllipsisPlacement>,
    width: f32,
    /// 已输出段落的累积高度。
    height: f32,
    /// 已输出段落的累积视觉行数。
    rows: u32,
}

impl DocumentBuilder {
    /// 只提交最终段落，静态行盒已经由提椠按高度和行数筛选。
    fn append(
        &mut self,
        huozi: &mut Huozi,
        result: &LayoutResult,
        source_map: &HuoziSourceMap,
        initial_text_style: &TextStyle,
        color_space: &ColorSpace,
    ) {
        if let Some(line) = &result.layout.empty_line
            && line.ellipsis.is_none()
        {
            self.height += line.bottom;
            self.rows += 1;
            return;
        }
        // 正文自带绘制层。仅无正文样式来源的标记需要另取段落默认绘制参数。
        let style = &result.input.paragraph_style;
        let default_paints = if (style.inline_ellipsis.is_some() || style.block_ellipsis.is_some())
            && result
                .lines
                .iter()
                .chain(&result.layout.empty_line)
                .any(|line| {
                    line.ellipsis
                        .as_ref()
                        .is_some_and(|marker| marker.style_source.is_none())
                }) {
            tiqian_paints(initial_text_style)
        } else {
            Vec::new()
        };
        let output = HuoziTiqianOutputAdapter::adapt(
            huozi,
            result,
            Some(source_map),
            &default_paints,
            color_space,
            self.rows,
            self.height,
            f32::INFINITY,
        );
        self.truncated |= result.layout.has_hidden_lines || !output.ellipses.is_empty();
        if self.ellipses.is_empty() {
            self.ellipses = output.ellipses;
        } else {
            self.ellipses.extend(output.ellipses);
        }
        if output.visual_lines == 0 {
            return;
        }
        self.width = self.width.max(output.width);
        self.height += output.height;
        self.rows += output.visual_lines;
        // 绘制元素与来源一一对应；空段可先占行，交互也可能从更晚的段落才开始。
        if self.glyphs.is_empty() {
            self.glyphs = output.glyphs;
            self.glyph_segments = output.glyph_segments;
        } else {
            self.glyphs.extend(output.glyphs);
            self.glyph_segments.extend(output.glyph_segments);
        }
        if self.interactions.is_empty() {
            self.interactions = output.interactions;
        } else {
            self.interactions.extend(output.interactions);
        }
    }

    fn finish(self) -> RichTextLayoutOutput {
        self::tiqian_output::build_layout_output(
            self.glyphs,
            &self.glyph_segments,
            self.interactions,
            self.truncated,
            self.ellipses,
            self.width,
            self.height,
        )
    }
}
