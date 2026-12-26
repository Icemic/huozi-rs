use csscolorparser::Color;
use tiqian::api::{
    InlineBoxStyle, InlineObjectMetrics, ParagraphBuilder, RubyAnnotation, TextStyleOverride,
};
use tiqian::core::geometry::{LayoutConstraints, ScalarOffset, TextRange};
use tiqian::core::text_model::{
    DecorationKind as TiqianDecorationKind, Ellipsis as TiqianEllipsis,
    FontSynthesis as TiqianFontSynthesis, InlineAttachment as TiqianInlineAttachment,
    InlineBoxOuterSpacing, InlineObjectBoundaryAdjustment,
    LastLineAlignment as TiqianLastLineAlignment, LayoutInput,
    LineLengthGrid as TiqianLineLengthGrid,
    MeasureAdaptiveFirstLineIndent as TiqianMeasureAdaptiveFirstLineIndent, ParagraphStyle,
    RichTextBackgroundMetricPolicy, RichTextBackgroundPaint, RichTextLayer, RichTextLayerKind,
    RichTextLinePaint, RichTextLinePattern, RichTextPaint,
    RubyLineHeightMode as TiqianRubyLineHeightMode, TabSize as TiqianTabSize,
    TextStyle as TiqianTextStyle, TextWrapMode as TiqianTextWrapMode,
    WhiteSpaceMode as TiqianWhiteSpaceMode, WritingMode as TiqianWritingMode,
};
use tiqian::core::units::Ic;

use crate::layout::{
    Ellipsis, FirstLineIndent, LayoutStyle, LineLengthGrid, MeasureAdaptiveFirstLineIndent,
    ParagraphAlignment, RubyLineHeightMode, TabSize, TextWrapMode, WhiteSpaceMode, WritingMode,
};
use crate::parser::{
    BackgroundMetricPolicy, DecorationKind, InlineBoxSpacing, InlineNode, InlineObject,
    InlineScopeKind, LinePattern, LineStyle, ParagraphStyleOverride, ParsedParagraph, RubyKind,
    SegmentId, SourceRange, TextSpan, TextStyle,
};

pub(crate) struct HuoziTiqianInput {
    pub(crate) layout_input: LayoutInput,
    pub(crate) source_map: HuoziSourceMap,
    /// 本段之后下一个可用的连续范围身份。
    pub(crate) continuity: u32,
}

/// 行内内容降级过程中累积的状态。
struct LoweringState {
    source_map_entries: Vec<HuoziSourceMapEntry>,
    /// 输入 segment 切换处的显示偏移，作为 Tiqian cluster 边界。
    boundaries: Vec<ScalarOffset>,
    last_segment_id: Option<SegmentId>,
    display_offset: i32,
}

impl LoweringState {
    fn new() -> Self {
        Self {
            source_map_entries: Vec::new(),
            boundaries: Vec::new(),
            last_segment_id: None,
            display_offset: 0,
        }
    }

    /// 记录一段显示文本，并在输入 segment 切换时声明一个 cluster 边界。
    fn push_text(&mut self, source_range: &SourceRange, length: i32) -> TextRange {
        let range = TextRange::new(
            ScalarOffset::new(self.display_offset),
            ScalarOffset::new(self.display_offset + length),
        );
        if self.last_segment_id != source_range.segment_id {
            self.boundaries.push(range.start());
            self.last_segment_id = source_range.segment_id.clone();
        }
        self.source_map_entries.push(HuoziSourceMapEntry {
            display_range: range,
            source_range: source_range.clone(),
        });
        self.display_offset += length;
        range
    }
}

pub(crate) struct HuoziTiqianInputAdapter;

impl HuoziTiqianInputAdapter {
    pub(crate) fn adapt(
        text_spans: &[TextSpan],
        layout_style: &LayoutStyle,
        initial_text_style: &TextStyle,
    ) -> HuoziTiqianInput {
        let mut builder = static_paragraph_builder(
            layout_style,
            initial_text_style,
            &ParagraphStyleOverride::default(),
            layout_style.box_height.unwrap_or(f64::INFINITY) as f32,
            0,
        );

        let mut state = LoweringState::new();
        let continuity = 0;
        for text_span in text_spans {
            for text_run in &text_span.runs {
                let run_length = text_run.text.chars().count() as i32;
                state.push_text(&text_run.source_range, run_length);
                let style = tiqian_text_style_override(&text_run.style);
                let paints = tiqian_paints(&text_run.style);

                builder.with_text_style(style, |builder| {
                    builder.with_paints(&paints, |builder| builder.push(&text_run.text));
                });
            }
        }
        let source_map = HuoziSourceMap {
            entries: state.source_map_entries,
        };
        builder.source_boundaries(state.boundaries);

        HuoziTiqianInput {
            layout_input: builder
                .build()
                .expect("Huozi 输入转换不会留下未关闭的 tiqian builder scope"),
            source_map,
            continuity,
        }
    }

    /// 适配一个结构化段落。
    ///
    /// `max_height` 是文档余高，`used_rows` 是已用行数，`continuity_base` 是本段的连续范围身份起点。
    pub(crate) fn adapt_paragraph(
        paragraph: &ParsedParagraph,
        layout_style: &LayoutStyle,
        initial_text_style: &TextStyle,
        max_height: f32,
        used_rows: u32,
        continuity_base: u32,
    ) -> HuoziTiqianInput {
        let mut builder = static_paragraph_builder(
            layout_style,
            initial_text_style,
            &paragraph.paragraph_style,
            max_height,
            used_rows,
        );

        let mut state = LoweringState::new();
        let mut continuity = continuity_base;
        append_nodes(
            &mut builder,
            &paragraph.nodes,
            &mut state,
            &mut continuity,
            false,
        );
        let source_map = HuoziSourceMap {
            entries: state.source_map_entries,
        };
        builder.source_boundaries(state.boundaries);

        HuoziTiqianInput {
            layout_input: builder
                .build()
                .expect("Huozi 结构化输入不会留下未关闭的 tiqian builder scope"),
            source_map,
            continuity,
        }
    }
}

fn append_nodes(
    builder: &mut ParagraphBuilder,
    nodes: &[InlineNode],
    state: &mut LoweringState,
    continuity: &mut u32,
    inside_ruby: bool,
) {
    for node in nodes {
        match node {
            InlineNode::Text(run) => {
                let length = run.text.chars().count() as i32;
                state.push_text(&run.source_range, length);
                let style = tiqian_text_style_override(&run.style);
                let paints = tiqian_paints(&run.style);
                builder.with_text_style(style, |builder| {
                    builder.with_paints(&paints, |builder| builder.push(&run.text));
                });
            }
            InlineNode::Object(object) if inside_ruby => {
                log::warn!("inline object inside ruby ignored");
            }
            InlineNode::Object(object) => append_object(builder, object, state),
            InlineNode::Scope { kind, children } if children.is_empty() => {
                log::warn!("empty rich-text scope ignored");
            }
            InlineNode::Scope { kind, children } => {
                with_inline_scope(
                    builder,
                    kind,
                    inside_ruby,
                    continuity,
                    &mut |builder, continuity, child_inside_ruby| {
                        append_nodes(builder, children, state, continuity, child_inside_ruby);
                    },
                );
            }
        }
    }
}

/// 以指定范围语义包裹一段 builder 内容，并分配该范围的身份。
///
/// 同一实现同时服务结构化解析结果与扁平富文本文档的投影，保证两侧的 scope 语义一致。
pub(crate) fn with_inline_scope(
    builder: &mut ParagraphBuilder,
    kind: &InlineScopeKind,
    inside_ruby: bool,
    continuity: &mut u32,
    content: &mut dyn FnMut(&mut ParagraphBuilder, &mut u32, bool),
) {
    let child_inside_ruby = inside_ruby || matches!(kind, InlineScopeKind::Ruby(_));
    match kind {
        InlineScopeKind::Background(style) => {
            let background = tiqian_background(style);
            let paints = tiqian_paints_from_parts(
                &style.fill_color,
                style.stroke.as_ref(),
                style.shadow.as_ref(),
            );
            let id = next_continuity(continuity);
            builder.with_rich_text(
                &[RichTextLayer {
                    kind: RichTextLayerKind::Background { background },
                    paints,
                    id: Some(id),
                }],
                |builder| content(builder, continuity, child_inside_ruby),
            );
        }
        InlineScopeKind::Underline(style) => {
            let paints = tiqian_paints_from_parts(
                &style.fill_color,
                style.stroke.as_ref(),
                style.shadow.as_ref(),
            );
            let id = next_continuity(continuity);
            builder.with_paints(&paints, |builder| {
                builder.with_rich_text(
                    &[RichTextLayer {
                        kind: RichTextLayerKind::Underline {
                            line: tiqian_line(style),
                        },
                        paints: paints.clone(),
                        id: Some(id),
                    }],
                    |builder| content(builder, continuity, child_inside_ruby),
                );
            });
        }
        InlineScopeKind::LineThrough(style) => {
            let paints = tiqian_paints_from_parts(
                &style.fill_color,
                style.stroke.as_ref(),
                style.shadow.as_ref(),
            );
            let id = next_continuity(continuity);
            builder.with_paints(&paints, |builder| {
                builder.with_rich_text(
                    &[RichTextLayer {
                        kind: RichTextLayerKind::LineThrough {
                            line: tiqian_line(style),
                        },
                        paints: paints.clone(),
                        id: Some(id),
                    }],
                    |builder| content(builder, continuity, child_inside_ruby),
                );
            });
        }
        InlineScopeKind::Ruby(style) => {
            let annotation = match style.kind {
                RubyKind::Pinyin => RubyAnnotation::builder(&style.text),
                RubyKind::Bopomofo => RubyAnnotation::builder(&style.text)
                    .kind(tiqian::core::text_model::RubyKind::Bopomofo),
            }
            .font_families(style.font_families.clone())
            .locale(style.locale.clone())
            .build();
            builder.with_ruby(annotation, |builder| {
                content(builder, continuity, child_inside_ruby)
            });
        }
        InlineScopeKind::Decoration(kind) => {
            let id = next_continuity(continuity);
            builder.with_decoration_with_id(id, (*kind).into(), |builder| {
                content(builder, continuity, child_inside_ruby)
            });
        }
        InlineScopeKind::Link { id, target } => {
            builder.with_link(id.clone(), target.clone(), |builder| {
                content(builder, continuity, child_inside_ruby)
            });
        }
        InlineScopeKind::Technical => {
            builder.with_technical(|builder| content(builder, continuity, child_inside_ruby));
        }
        InlineScopeKind::InlineCode(style) => {
            let paints = tiqian_paints_from_parts(
                &style.background.fill_color,
                style.background.stroke.as_ref(),
                style.background.shadow.as_ref(),
            );
            let id = next_continuity(continuity);
            builder.with_paints(&paints, |builder| {
                builder.with_inline_code_with_id(
                    id,
                    tiqian_text_style_override(&style.text_style),
                    tiqian_background(&style.background),
                    |builder| content(builder, continuity, child_inside_ruby),
                );
            });
        }
        InlineScopeKind::AutoSpaceSuppressed => {
            builder.with_auto_space_suppressed(|builder| {
                content(builder, continuity, child_inside_ruby)
            });
        }
        InlineScopeKind::InlineBox(style) => {
            builder.with_inline_box(
                InlineBoxStyle::with_all(
                    style.start,
                    style.end,
                    match style.spacing {
                        InlineBoxSpacing::Narrow => InlineBoxOuterSpacing::Narrow,
                        InlineBoxSpacing::Source => InlineBoxOuterSpacing::Source,
                    },
                ),
                |builder| content(builder, continuity, child_inside_ruby),
            );
        }
    }
}

fn next_continuity(continuity: &mut u32) -> u32 {
    let value = *continuity;
    *continuity += 1;
    value
}

fn append_object(builder: &mut ParagraphBuilder, object: &InlineObject, state: &mut LoweringState) {
    let length = object.alt.chars().count() as i32;
    let metrics = InlineObjectMetrics::builder(object.width, object.ascent, object.descent)
        .leading_boundary(InlineObjectBoundaryAdjustment::FIXED)
        .trailing_boundary(InlineObjectBoundaryAdjustment::FIXED)
        .build();
    if builder
        .inline_object(object.id.clone(), &object.alt, metrics)
        .is_ok()
    {
        state.push_text(&object.source_range, length);
    } else {
        log::warn!("inline object ignored by tiqian builder");
    }
}

pub(crate) struct HuoziSourceMap {
    pub(crate) entries: Vec<HuoziSourceMapEntry>,
}

pub(crate) struct HuoziSourceMapEntry {
    pub(crate) display_range: TextRange,
    pub(crate) source_range: SourceRange,
}

pub(crate) fn tiqian_text_style(style: &TextStyle) -> TiqianTextStyle {
    TiqianTextStyle::builder()
        .font_families(style.font_families.clone())
        .font_size(style.font_size as f32)
        .locale(style.locale.clone())
        .font_weight(style.font_weight)
        .italic(style.italic)
        .font_synthesis(style.font_synthesis.into())
        .baseline_shift(style.baseline_shift)
        .inline_attachment(match style.inline_attachment {
            crate::parser::InlineAttachment::None => TiqianInlineAttachment::None,
            crate::parser::InlineAttachment::Previous => TiqianInlineAttachment::Previous,
        })
        .build()
}

pub(crate) fn tiqian_text_style_override(style: &TextStyle) -> TextStyleOverride {
    TextStyleOverride::builder()
        .font_families(style.font_families.clone())
        .font_size(style.font_size as f32)
        .locale(style.locale.clone())
        .font_weight(style.font_weight)
        .italic(style.italic)
        .font_synthesis(style.font_synthesis.into())
        .baseline_shift(style.baseline_shift)
        .inline_attachment(match style.inline_attachment {
            crate::parser::InlineAttachment::None => TiqianInlineAttachment::None,
            crate::parser::InlineAttachment::Previous => TiqianInlineAttachment::Previous,
        })
        .build()
}

impl From<crate::parser::FontSynthesis> for TiqianFontSynthesis {
    fn from(value: crate::parser::FontSynthesis) -> Self {
        match value {
            crate::parser::FontSynthesis::None => TiqianFontSynthesis::NONE,
            crate::parser::FontSynthesis::Weight => TiqianFontSynthesis::WEIGHT,
            crate::parser::FontSynthesis::Style => TiqianFontSynthesis::STYLE,
            crate::parser::FontSynthesis::All => TiqianFontSynthesis::ALL,
        }
    }
}

/// 静态入口共用文档约束和标记配置。编辑投影只取下方的基础段落样式。
fn static_paragraph_builder(
    layout: &LayoutStyle,
    text: &TextStyle,
    overrides: &ParagraphStyleOverride,
    max_height: f32,
    used_rows: u32,
) -> ParagraphBuilder {
    let max_width = layout.box_width.unwrap_or(f64::INFINITY) as f32;
    let max_lines = layout.max_lines.map_or(i32::MAX, |limit| {
        limit.saturating_sub(used_rows).min(i32::MAX as u32) as i32
    });
    let mut style = paragraph_style(layout, text, overrides);
    let resolve = |marker: &Option<Option<Ellipsis>>, default: &Option<Ellipsis>| {
        marker
            .as_ref()
            .unwrap_or(default)
            .as_ref()
            .map(|value| TiqianEllipsis::new(value.text.as_str()).offset(value.offset as f32))
    };
    style.inline_ellipsis = resolve(&overrides.inline_ellipsis, &layout.inline_ellipsis);
    style.block_ellipsis = resolve(&overrides.block_ellipsis, &layout.block_ellipsis);
    let mut builder =
        ParagraphBuilder::new(LayoutConstraints::new(max_width, max_height, max_lines));
    builder
        .text_style(tiqian_text_style(text))
        .paragraph_style(style);
    builder
}

pub(crate) fn paragraph_style(
    layout_style: &LayoutStyle,
    initial_text_style: &TextStyle,
    override_style: &ParagraphStyleOverride,
) -> ParagraphStyle {
    ParagraphStyle::builder()
        .line_height(override_style.line_height.or(Some(
            (initial_text_style.font_size * layout_style.line_height) as f32,
        )))
        .first_line_indent(override_style.indent.unwrap_or(layout_style.indent).to_ic())
        .first_line_indent_policy(
            override_style
                .first_line_indent_policy
                .unwrap_or(layout_style.first_line_indent_policy)
                .into(),
        )
        .block_indent(Ic {
            count: override_style
                .block_indent
                .unwrap_or(layout_style.block_indent as f32),
        })
        .last_line_alignment(tiqian_last_line_alignment(
            layout_style,
            override_style.last_line_alignment,
        ))
        .writing_mode(
            override_style
                .writing_mode
                .unwrap_or(layout_style.writing_mode)
                .into(),
        )
        .line_length_grid(
            LineLengthGrid {
                enabled: override_style
                    .line_length_grid
                    .unwrap_or(layout_style.line_length_grid.enabled),
                body_alignment: override_style
                    .line_length_grid_body_alignment
                    .unwrap_or(layout_style.line_length_grid.body_alignment),
            }
            .into(),
        )
        .white_space(
            override_style
                .white_space
                .unwrap_or(layout_style.white_space)
                .into(),
        )
        .text_wrap(
            override_style
                .text_wrap
                .unwrap_or(layout_style.text_wrap)
                .into(),
        )
        .tab_size(
            override_style
                .tab_size
                .map_or(layout_style.tab_size, |multiple| {
                    TabSize::SpaceAdvanceMultiple(multiple as f64)
                })
                .into(),
        )
        .ruby_line_height_mode(
            override_style
                .ruby_line_height_mode
                .unwrap_or(layout_style.ruby_line_height_mode)
                .into(),
        )
        .inline_object_minimum_clearance_em(
            override_style
                .inline_object_minimum_clearance
                .unwrap_or(layout_style.inline_object_minimum_clearance as f32),
        )
        .emphasis_dot_gap_em(
            override_style
                .emphasis_dot_gap
                .unwrap_or(layout_style.emphasis_dot_gap as f32),
        )
        .build()
}

impl FirstLineIndent {
    /// 固定缩进转为 Tiqian 的 `Ic`；`Auto` 不提供显式值，交由策略决定。
    fn to_ic(self) -> Option<Ic> {
        self.fixed_count().map(|count| Ic {
            count: count as f32,
        })
    }
}

impl From<ParagraphAlignment> for TiqianLastLineAlignment {
    fn from(alignment: ParagraphAlignment) -> Self {
        match alignment {
            ParagraphAlignment::Start => Self::Start,
            ParagraphAlignment::Center => Self::Center,
            ParagraphAlignment::End => Self::End,
        }
    }
}

impl From<MeasureAdaptiveFirstLineIndent> for TiqianMeasureAdaptiveFirstLineIndent {
    fn from(policy: MeasureAdaptiveFirstLineIndent) -> Self {
        Self::new(
            policy.short_below_em as f32,
            policy.short_em as f32,
            policy.long_em as f32,
        )
    }
}

impl From<LineLengthGrid> for TiqianLineLengthGrid {
    fn from(grid: LineLengthGrid) -> Self {
        Self::new(grid.enabled, grid.body_alignment.map(Into::into))
    }
}

impl From<RubyLineHeightMode> for TiqianRubyLineHeightMode {
    fn from(mode: RubyLineHeightMode) -> Self {
        match mode {
            RubyLineHeightMode::PerLine => Self::PerLine,
            RubyLineHeightMode::UniformParagraph => Self::UniformParagraph,
        }
    }
}

impl From<WritingMode> for TiqianWritingMode {
    fn from(mode: WritingMode) -> Self {
        match mode {
            WritingMode::HorizontalTb => Self::HorizontalTb,
            WritingMode::VerticalRl => Self::VerticalRl,
        }
    }
}

impl From<WhiteSpaceMode> for TiqianWhiteSpaceMode {
    fn from(mode: WhiteSpaceMode) -> Self {
        match mode {
            WhiteSpaceMode::Collapse => Self::Collapse,
            WhiteSpaceMode::PreserveBreaks => Self::PreserveBreaks,
            WhiteSpaceMode::Preserve => Self::Preserve,
            WhiteSpaceMode::BreakSpaces => Self::BreakSpaces,
        }
    }
}

impl From<TextWrapMode> for TiqianTextWrapMode {
    fn from(mode: TextWrapMode) -> Self {
        match mode {
            TextWrapMode::Wrap => Self::Wrap,
            TextWrapMode::NoWrap => Self::NoWrap,
        }
    }
}

impl From<TabSize> for TiqianTabSize {
    fn from(size: TabSize) -> Self {
        match size {
            TabSize::SpaceAdvanceMultiple(multiple) => Self::SpaceAdvanceMultiple(multiple as f32),
            TabSize::LayoutUnits(units) => Self::LayoutUnits(units as f32),
        }
    }
}

fn tiqian_last_line_alignment(
    layout_style: &LayoutStyle,
    override_alignment: Option<ParagraphAlignment>,
) -> TiqianLastLineAlignment {
    let alignment = if layout_style
        .box_width
        .is_some_and(|width| (width as f32).is_finite())
    {
        override_alignment.unwrap_or(layout_style.align)
    } else {
        ParagraphAlignment::Start
    };
    alignment.into()
}

fn tiqian_background(style: &crate::parser::BackgroundStyle) -> RichTextBackgroundPaint {
    let mut builder = RichTextBackgroundPaint::builder()
        .horizontal_padding(style.padding_x)
        .vertical_padding(style.padding_y)
        .corner_radius(style.radius)
        .metric_policy(match style.metric_policy {
            BackgroundMetricPolicy::MarkedFaces => RichTextBackgroundMetricPolicy::MarkedFaces,
            BackgroundMetricPolicy::UniformTextStyle => {
                RichTextBackgroundMetricPolicy::UniformTextStyle
            }
            BackgroundMetricPolicy::UniformParagraphStyle => {
                RichTextBackgroundMetricPolicy::UniformParagraphStyle
            }
        })
        .adjacent_same_style_clearance(style.clearance);
    if let Some(radius) = style.continuation_radius {
        builder = builder.continuation_corner_radius(radius);
    }
    builder.build()
}

fn tiqian_line(style: &LineStyle) -> RichTextLinePaint {
    RichTextLinePaint {
        thickness: style.thickness,
        pattern: match &style.pattern {
            LinePattern::Solid => RichTextLinePattern::Solid,
            LinePattern::Dashed {
                dash_length,
                gap_length,
            } => RichTextLinePattern::Dashed {
                dash_length: *dash_length,
                gap_length: *gap_length,
            },
            LinePattern::Dotted { gap_length } => RichTextLinePattern::Dotted {
                gap_length: *gap_length,
            },
        },
        adjacent_same_style_clearance: style.clearance,
    }
}

impl From<DecorationKind> for TiqianDecorationKind {
    fn from(kind: DecorationKind) -> Self {
        match kind {
            DecorationKind::Emphasis => Self::Emphasis,
            DecorationKind::Mourning => Self::Mourning,
            DecorationKind::ProperNoun => Self::ProperNoun,
            DecorationKind::BookTitle => Self::BookTitle,
        }
    }
}

pub(crate) fn tiqian_paints(style: &TextStyle) -> Vec<RichTextPaint> {
    tiqian_paints_from_parts(
        &style.fill_color,
        style.stroke.as_ref(),
        style.shadow.as_ref(),
    )
}

fn tiqian_paints_from_parts(
    fill_color: &Color,
    stroke: Option<&crate::parser::StrokeStyle>,
    shadow: Option<&crate::parser::ShadowStyle>,
) -> Vec<RichTextPaint> {
    let mut paints = vec![RichTextPaint::Fill {
        argb: color_to_argb(fill_color),
    }];

    if let Some(stroke) = stroke {
        paints.push(RichTextPaint::Stroke {
            argb: color_to_argb(&stroke.stroke_color),
            width: stroke.stroke_width,
        });
    }

    if let Some(shadow) = shadow {
        paints.push(RichTextPaint::Shadow {
            argb: color_to_argb(&shadow.shadow_color),
            offset_x: shadow.shadow_offset_x,
            offset_y: shadow.shadow_offset_y,
            blur_radius: shadow.shadow_blur,
            spread_radius: shadow.shadow_width,
        });
    }

    paints
}

fn color_to_argb(color: &Color) -> i32 {
    let [red, green, blue, alpha] = color.to_rgba8();
    u32::from_be_bytes([alpha, red, green, blue]) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::ParagraphAlignment;
    use crate::parser::{
        BackgroundStyle, InlineNode, InlineObject, InlineObjectBoundary, InlineScopeKind,
        ParsedParagraph, ScalarOffset as HuoziScalarOffset, SegmentId, TextRun,
    };

    #[test]
    fn preserves_run_geometry_paint_and_source_identity() {
        let first_run = TextRun {
            text: "你".to_string(),
            style: TextStyle::default(),
            source_range: SourceRange {
                segment_id: Some(SegmentId::Lite(1)),
                start: HuoziScalarOffset(3),
                end: HuoziScalarOffset(4),
            },
        };
        let second_run = TextRun {
            text: "好".to_string(),
            style: TextStyle {
                font_size: 48.0,
                font_synthesis: crate::parser::FontSynthesis::Style,
                stroke: Some(crate::parser::StrokeStyle {
                    stroke_color: Color::from_rgba8(255, 0, 0, 255),
                    stroke_width: 2.0,
                }),
                ..TextStyle::default()
            },
            source_range: SourceRange {
                segment_id: Some(SegmentId::Lite(2)),
                start: HuoziScalarOffset(5),
                end: HuoziScalarOffset(6),
            },
        };
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![first_run, second_run],
                span_id: None,
            }],
            &LayoutStyle::default(),
            &TextStyle::default(),
        );

        assert_eq!(input.layout_input.content.text.as_str(), "你好");
        assert_eq!(input.layout_input.content.spans.len(), 1);
        assert_eq!(input.layout_input.content.spans[0].style.font_size, 48.0);
        assert_eq!(
            input.layout_input.content.spans[0].style.font_synthesis,
            TiqianFontSynthesis::STYLE
        );
        assert_eq!(input.layout_input.rich_text.len(), 2);
        assert_eq!(input.source_map.entries.len(), 2);
        assert_eq!(
            input.source_map.entries[0].display_range,
            TextRange::new(ScalarOffset::new(0), ScalarOffset::new(1))
        );
        assert_eq!(
            input.source_map.entries[1].display_range,
            TextRange::new(ScalarOffset::new(1), ScalarOffset::new(2))
        );
        assert_eq!(
            input.source_map.entries[0].source_range.segment_id,
            Some(SegmentId::Lite(1))
        );
        assert_eq!(
            input.source_map.entries[0].source_range.start,
            HuoziScalarOffset(3)
        );
        assert_eq!(
            input.source_map.entries[0].source_range.end,
            HuoziScalarOffset(4)
        );
        assert_eq!(
            input.source_map.entries[1].source_range.segment_id,
            Some(SegmentId::Lite(2))
        );
        assert_eq!(
            input.source_map.entries[1].source_range.start,
            HuoziScalarOffset(5)
        );
        assert_eq!(
            input.source_map.entries[1].source_range.end,
            HuoziScalarOffset(6)
        );
        assert_eq!(
            input.layout_input.rich_text[1].range,
            TextRange::new(ScalarOffset::new(1), ScalarOffset::new(2))
        );

        let paints = &input.layout_input.rich_text[1].layers[0].paints;
        assert_eq!(
            paints[0],
            RichTextPaint::Fill {
                argb: 0xFF000000_u32 as i32,
            }
        );
        assert_eq!(
            paints[1],
            RichTextPaint::Stroke {
                argb: 0xFFFF0000_u32 as i32,
                width: 2.0,
            }
        );
    }

    #[test]
    fn coalesces_adjacent_runs_with_identical_tiqian_style_and_paint() {
        let first_run = TextRun {
            text: "你".to_string(),
            style: TextStyle::default(),
            source_range: SourceRange::default(),
        };
        let second_run = TextRun {
            text: "好".to_string(),
            style: TextStyle::default(),
            source_range: SourceRange::default(),
        };
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![first_run, second_run],
                span_id: None,
            }],
            &LayoutStyle::default(),
            &TextStyle::default(),
        );

        assert_eq!(input.layout_input.content.text.as_str(), "你好");
        assert!(input.layout_input.content.spans.is_empty());
        assert_eq!(input.layout_input.rich_text.len(), 1);
        assert_eq!(
            input.layout_input.rich_text[0].range,
            TextRange::new(ScalarOffset::new(0), ScalarOffset::new(2))
        );
        assert_eq!(input.source_map.entries.len(), 2);
        assert_eq!(
            input.source_map.entries[0].display_range,
            TextRange::new(ScalarOffset::new(0), ScalarOffset::new(1))
        );
        assert_eq!(
            input.source_map.entries[1].display_range,
            TextRange::new(ScalarOffset::new(1), ScalarOffset::new(2))
        );
    }

    #[test]
    fn converts_colors_to_argb() {
        assert_eq!(
            color_to_argb(&Color::from_rgba8(0x12, 0x34, 0x56, 0x78)),
            0x7812_3456_u32 as i32
        );
    }

    #[test]
    fn maps_layout_align_to_tiqian_and_degrades_without_width() {
        let text_spans = [TextSpan {
            runs: vec![TextRun {
                text: "甲".to_owned(),
                style: TextStyle::default(),
                source_range: SourceRange::default(),
            }],
            span_id: None,
        }];
        for (align, expected) in [
            (ParagraphAlignment::Start, TiqianLastLineAlignment::Start),
            (ParagraphAlignment::Center, TiqianLastLineAlignment::Center),
            (ParagraphAlignment::End, TiqianLastLineAlignment::End),
        ] {
            let input = HuoziTiqianInputAdapter::adapt(
                &text_spans,
                &LayoutStyle {
                    box_width: Some(160.0),
                    align,
                    ..LayoutStyle::default()
                },
                &TextStyle::default(),
            );
            assert_eq!(
                input.layout_input.paragraph_style.last_line_alignment,
                expected
            );
        }

        let input = HuoziTiqianInputAdapter::adapt(
            &text_spans,
            &LayoutStyle {
                align: ParagraphAlignment::Center,
                ..LayoutStyle::default()
            },
            &TextStyle::default(),
        );
        assert_eq!(
            input.layout_input.paragraph_style.last_line_alignment,
            TiqianLastLineAlignment::Start
        );

        let input = HuoziTiqianInputAdapter::adapt(
            &text_spans,
            &LayoutStyle {
                box_width: Some(f64::INFINITY),
                align: ParagraphAlignment::End,
                ..LayoutStyle::default()
            },
            &TextStyle::default(),
        );
        assert_eq!(
            input.layout_input.paragraph_style.last_line_alignment,
            TiqianLastLineAlignment::Start
        );
    }

    #[test]
    fn paragraph_override_takes_priority_over_layout_align() {
        let paragraph = ParsedParagraph {
            paragraph_style: ParagraphStyleOverride {
                last_line_alignment: Some(ParagraphAlignment::End),
                ..ParagraphStyleOverride::default()
            },
            ..ParsedParagraph::default()
        };
        let input = HuoziTiqianInputAdapter::adapt_paragraph(
            &paragraph,
            &LayoutStyle {
                box_width: Some(160.0),
                align: ParagraphAlignment::Center,
                ..LayoutStyle::default()
            },
            &TextStyle::default(),
            f32::INFINITY,
            0,
            0,
        );

        assert_eq!(
            input.layout_input.paragraph_style.last_line_alignment,
            TiqianLastLineAlignment::End
        );
    }

    #[test]
    fn adapts_structured_scope_object_and_source_ranges() {
        let text_run = TextRun {
            text: "甲".to_string(),
            style: TextStyle::default(),
            source_range: SourceRange {
                segment_id: Some(SegmentId::Lite(1)),
                start: HuoziScalarOffset(5),
                end: HuoziScalarOffset(6),
            },
        };
        let paragraph = ParsedParagraph {
            nodes: vec![
                InlineNode::Scope {
                    kind: InlineScopeKind::Background(BackgroundStyle::default()),
                    children: vec![InlineNode::Scope {
                        kind: InlineScopeKind::Link {
                            id: None,
                            target: "https://example.com".to_string(),
                        },
                        children: vec![InlineNode::Text(text_run)],
                    }],
                },
                InlineNode::Object(InlineObject {
                    id: None,
                    alt: "锚".to_string(),
                    width: 12.0,
                    ascent: 9.0,
                    descent: 3.0,
                    leading_boundary: InlineObjectBoundary::Fixed,
                    trailing_boundary: InlineObjectBoundary::Fixed,
                    source_range: SourceRange {
                        segment_id: Some(SegmentId::Lite(2)),
                        start: HuoziScalarOffset(8),
                        end: HuoziScalarOffset(20),
                    },
                }),
            ],
            ..Default::default()
        };

        let input = HuoziTiqianInputAdapter::adapt_paragraph(
            &paragraph,
            &LayoutStyle::default(),
            &TextStyle::default(),
            f32::INFINITY,
            0,
            0,
        );

        assert_eq!(input.layout_input.content.text.as_str(), "甲锚");
        assert_eq!(input.layout_input.inline_objects.len(), 1);
        assert_eq!(
            input.layout_input.inline_objects[0].range,
            TextRange::new(ScalarOffset::new(1), ScalarOffset::new(2))
        );
        assert!(input.layout_input.rich_text.iter().any(|span| {
            span.semantics.iter().any(|semantic| {
                matches!(
                    semantic,
                    tiqian::core::text_model::RichTextSemantic::Link { target, .. }
                        if target == "https://example.com"
                )
            })
        }));
        assert_eq!(input.source_map.entries.len(), 2);
        assert_eq!(
            input.source_map.entries[0].display_range,
            TextRange::new(ScalarOffset::new(0), ScalarOffset::new(1))
        );
        assert_eq!(
            input.source_map.entries[1].source_range.segment_id,
            Some(SegmentId::Lite(2))
        );
    }

    #[test]
    fn static_ellipsis_overrides_are_independent_of_the_editing_style() {
        let layout = LayoutStyle {
            box_width: Some(200.0),
            box_height: Some(100.0),
            max_lines: Some(3),
            inline_ellipsis: Some(Ellipsis::new("中 More\r\n文").offset(-3.5)),
            block_ellipsis: Some(Ellipsis::new("……").offset(12.0)),
            ..Default::default()
        };
        let text = TextStyle::default();
        let plain = HuoziTiqianInputAdapter::adapt(&[], &layout, &text).layout_input;
        assert_eq!(3, plain.constraints.max_lines());
        assert_eq!(100.0, plain.constraints.max_height());
        assert_eq!(
            Some(TiqianEllipsis::new("中 More\r\n文").offset(-3.5)),
            plain.paragraph_style.inline_ellipsis
        );
        assert_eq!(
            Some(TiqianEllipsis::new("……").offset(12.0)),
            plain.paragraph_style.block_ellipsis
        );

        let mut paragraph = ParsedParagraph::default();
        paragraph.paragraph_style.inline_ellipsis = Some(None);
        let rich = HuoziTiqianInputAdapter::adapt_paragraph(&paragraph, &layout, &text, 52.0, 1, 0)
            .layout_input;
        assert_eq!(52.0, rich.constraints.max_height());
        assert_eq!(2, rich.constraints.max_lines());
        assert_eq!(None, rich.paragraph_style.inline_ellipsis);
        assert_eq!(
            plain.paragraph_style.block_ellipsis,
            rich.paragraph_style.block_ellipsis
        );
        paragraph.paragraph_style.block_ellipsis = Some(Some(Ellipsis::new("").offset(-1.0)));
        let rich = HuoziTiqianInputAdapter::adapt_paragraph(&paragraph, &layout, &text, 52.0, 1, 0)
            .layout_input;
        assert_eq!(
            Some(TiqianEllipsis::new("").offset(-1.0)),
            rich.paragraph_style.block_ellipsis
        );
        let editing = paragraph_style(&layout, &text, &paragraph.paragraph_style);
        assert!(editing.inline_ellipsis.is_none() && editing.block_ellipsis.is_none());
    }

    #[test]
    fn layout_style_maps_every_paragraph_style_field() {
        let layout_style = LayoutStyle {
            box_width: Some(320.0),
            indent: FirstLineIndent::Fixed(1.0),
            first_line_indent_policy: MeasureAdaptiveFirstLineIndent::new(10.0, 1.0, 3.0),
            block_indent: 0.5,
            writing_mode: WritingMode::VerticalRl,
            line_length_grid: LineLengthGrid::new(true, Some(ParagraphAlignment::End)),
            ruby_line_height_mode: RubyLineHeightMode::UniformParagraph,
            inline_object_minimum_clearance: 0.3,
            emphasis_dot_gap: 0.4,
            ..LayoutStyle::default()
        };
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan::default()],
            &layout_style,
            &TextStyle::default(),
        );
        let style = input.layout_input.paragraph_style;

        assert_eq!(style.first_line_indent, Some(Ic { count: 1.0 }));
        assert_eq!(
            style.first_line_indent_policy,
            TiqianMeasureAdaptiveFirstLineIndent::new(10.0, 1.0, 3.0)
        );
        assert_eq!(style.block_indent, Ic { count: 0.5 });
        assert_eq!(style.writing_mode, TiqianWritingMode::VerticalRl);
        assert_eq!(
            style.line_length_grid,
            TiqianLineLengthGrid::new(true, Some(TiqianLastLineAlignment::End))
        );
        assert_eq!(
            style.ruby_line_height_mode,
            TiqianRubyLineHeightMode::UniformParagraph
        );
        assert_eq!(style.inline_object_minimum_clearance_em, 0.3);
        assert_eq!(style.emphasis_dot_gap_em, 0.4);
    }

    #[test]
    fn paragraph_override_maps_auto_indent_and_grid_body_alignment() {
        let paragraph = ParsedParagraph {
            paragraph_style: ParagraphStyleOverride {
                indent: Some(FirstLineIndent::Auto),
                first_line_indent_policy: Some(MeasureAdaptiveFirstLineIndent::new(8.0, 1.0, 2.0)),
                writing_mode: Some(WritingMode::VerticalRl),
                line_length_grid_body_alignment: Some(Some(ParagraphAlignment::Center)),
                ..ParagraphStyleOverride::default()
            },
            ..ParsedParagraph::default()
        };
        let layout_style = LayoutStyle {
            box_width: Some(320.0),
            indent: FirstLineIndent::Fixed(0.0),
            ..LayoutStyle::default()
        };
        let input = HuoziTiqianInputAdapter::adapt_paragraph(
            &paragraph,
            &layout_style,
            &TextStyle::default(),
            f32::INFINITY,
            0,
            0,
        );
        let style = input.layout_input.paragraph_style;

        assert_eq!(style.first_line_indent, None);
        assert_eq!(
            style.first_line_indent_policy,
            TiqianMeasureAdaptiveFirstLineIndent::new(8.0, 1.0, 2.0)
        );
        assert_eq!(style.writing_mode, TiqianWritingMode::VerticalRl);
        assert_eq!(
            style.line_length_grid.body_alignment,
            Some(TiqianLastLineAlignment::Center)
        );
    }
}
