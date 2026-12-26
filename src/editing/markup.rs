use core::fmt::Write as _;

use csscolorparser::Color;
use tiqian::core::geometry::{ScalarOffset, TextRange};

use crate::layout::{
    FirstLineIndent, MeasureAdaptiveFirstLineIndent, ParagraphAlignment, RubyLineHeightMode,
    TextWrapMode, WhiteSpaceMode, WritingMode,
};
use crate::parser::{
    BackgroundMetricPolicy, BackgroundStyle, DecorationKind, FontSynthesis, InlineBoxSpacing,
    InlineBoxStyle, InlineScopeKind, LinePattern, LineStyle, ParagraphStyleOverride, RubyKind,
    RubyStyle, ShadowStyle, StrokeStyle, TextStyle,
};

use super::rich_document::{RichDocument, RichInlineObject};
use super::rich_projection::{ProjectionData, ProjectionState, visit_region};

impl RichDocument {
    /// 将文档规范序列化为标准 `[` `]` 标记文本。
    ///
    /// 样式只输出与继承样式不同的追加属性；取消样式通过拆分或裁剪范围表达，不产生取消标记。
    pub fn to_markup(&self) -> String {
        let mut out = String::new();
        for (index, paragraph) in self.paragraphs.iter().enumerate() {
            if index > 0 {
                push_br(&mut out, &paragraph.paragraph_style);
            } else if paragraph.paragraph_style != ParagraphStyleOverride::default() {
                log::warn!("first paragraph style override cannot be represented in markup");
            }
            let end = paragraph.scalar_len();
            let data = ProjectionData::new(paragraph, end.value());
            let mut state = ProjectionState::new(&paragraph.text);
            emit_children(
                &mut out,
                &data,
                &mut state,
                &data.roots,
                TextRange::new(ScalarOffset::ZERO, end),
                &self.initial_text_style,
                &self.initial_text_style,
            );
        }
        out
    }
}

/// 分开跟踪文档继承值与解析写回标记时的继承值。`code` 的背景属性也参与文字解析。
fn emit_children(
    out: &mut String,
    data: &ProjectionData<'_>,
    state: &mut ProjectionState<'_>,
    children: &[usize],
    bounds: TextRange,
    inherited_style: &TextStyle,
    parsed_style: &TextStyle,
) {
    let region = |out: &mut String, state: &mut ProjectionState<'_>, start, end| {
        visit_region(data, state, start, end, |text, style, object| {
            if let Some(object) = object {
                push_object(out, object, text);
            } else {
                push_styled_text(out, text, style.unwrap_or(inherited_style), parsed_style);
            }
        });
    };
    let mut cursor = bounds.start();
    for &index in children {
        let span = &data.spans[index];
        region(out, state, cursor, span.range.start());
        emit_scope(out, data, state, index, inherited_style, parsed_style);
        cursor = span.range.end();
    }
    region(out, state, cursor, bounds.end());
}

fn emit_scope(
    out: &mut String,
    data: &ProjectionData<'_>,
    state: &mut ProjectionState<'_>,
    index: usize,
    inherited_style: &TextStyle,
    parsed_style: &TextStyle,
) {
    let resolved = &data.spans[index];
    let children = &data.children[index];
    let range = resolved.range;
    if let InlineScopeKind::InlineCode(style) = &resolved.span.kind {
        let background_attrs = background_style_attrs(&style.background);
        // code 的颜色、描边和阴影会覆盖外层同名属性，只在内部正文补回差异。
        let mut outer_style = style.text_style.clone();
        if style.background.fill_color != BackgroundStyle::default().fill_color {
            outer_style.fill_color = parsed_style.fill_color;
        }
        if style.background.stroke.is_some() {
            outer_style.stroke.clone_from(&parsed_style.stroke);
        }
        if style.background.shadow.is_some() {
            outer_style.shadow.clone_from(&parsed_style.shadow);
        }
        let (text_attrs, italic_override) = text_style_diff_attrs(&outer_style, parsed_style);
        let mut child_style = outer_style;
        if style.background.fill_color != BackgroundStyle::default().fill_color {
            child_style.fill_color = style.background.fill_color;
        }
        if let Some(stroke) = &style.background.stroke {
            child_style.stroke = Some(stroke.clone());
        }
        if let Some(shadow) = &style.background.shadow {
            child_style.shadow = Some(shadow.clone());
        }
        let has_text_attrs = !text_attrs.is_empty();
        if has_text_attrs {
            push_start_tag(out, "span", &text_attrs);
        }
        if let Some(italic) = italic_override {
            push_italic_tag_start(out, italic);
        }
        push_start_tag(out, "code", &background_attrs);
        emit_children(
            out,
            data,
            state,
            children,
            range,
            &style.text_style,
            &child_style,
        );
        push_end_tag(out, "code");
        if italic_override.is_some() {
            push_end_tag(out, "italic");
        }
        if has_text_attrs {
            push_end_tag(out, "span");
        }
        return;
    }
    let (tag, attrs) = scope_tag_and_attrs(&resolved.span.kind);
    push_start_tag(out, tag, &attrs);
    emit_children(
        out,
        data,
        state,
        children,
        range,
        inherited_style,
        parsed_style,
    );
    push_end_tag(out, tag);
}

fn push_styled_text(out: &mut String, text: &str, style: &TextStyle, inherited: &TextStyle) {
    let (attrs, italic_override) = text_style_diff_attrs(style, inherited);
    let has_attrs = !attrs.is_empty();
    if has_attrs {
        push_start_tag(out, "span", &attrs);
    }
    if let Some(italic) = italic_override {
        push_italic_tag_start(out, italic);
    }
    push_escaped_text(out, text);
    if italic_override.is_some() {
        push_end_tag(out, "italic");
    }
    if has_attrs {
        push_end_tag(out, "span");
    }
}

fn push_object(out: &mut String, object: &RichInlineObject, alt: &str) {
    let mut attrs = Vec::new();
    if let Some(id) = object.id.as_ref()
        && !id.is_empty()
    {
        attrs.push(("id", id.clone()));
    }
    attrs.push(("alt", alt.to_string()));
    attrs.push(("width", format_f32(object.width)));
    attrs.push(("ascent", format_f32(object.ascent)));
    attrs.push(("descent", format_f32(object.descent)));
    push_self_closing_tag(out, "object", &attrs);
}

fn push_italic_tag_start(out: &mut String, italic: bool) {
    if italic {
        push_start_tag(out, "italic", &[]);
    } else {
        push_start_tag(out, "italic", &[("italic", "false".to_string())]);
    }
}

fn scope_tag_and_attrs(kind: &InlineScopeKind) -> (&'static str, Vec<(&'static str, String)>) {
    match kind {
        InlineScopeKind::Background(style) => ("background", background_style_attrs(style)),
        InlineScopeKind::Underline(style) => ("underline", line_style_attrs(style)),
        InlineScopeKind::LineThrough(style) => ("lineThrough", line_style_attrs(style)),
        InlineScopeKind::Ruby(style) => (ruby_tag(style.kind), ruby_style_attrs(style)),
        InlineScopeKind::Decoration(kind) => (decoration_tag(*kind), Vec::new()),
        InlineScopeKind::Link { id, target } => {
            let mut attrs = vec![("target", target.clone())];
            if let Some(id) = id
                && !id.is_empty()
            {
                attrs.push(("id", id.clone()));
            }
            ("link", attrs)
        }
        InlineScopeKind::Technical => ("technical", Vec::new()),
        // InlineCode 由 emit_scope 单独处理。
        InlineScopeKind::InlineCode(_) => ("code", Vec::new()),
        InlineScopeKind::AutoSpaceSuppressed => ("noAutoSpace", Vec::new()),
        InlineScopeKind::InlineBox(style) => ("box", inline_box_attrs(style)),
    }
}

fn background_style_attrs(style: &BackgroundStyle) -> Vec<(&'static str, String)> {
    let default = BackgroundStyle::default();
    let mut attrs = Vec::new();
    if style.fill_color != default.fill_color {
        attrs.push(("color", format_color(style.fill_color)));
    }
    if let Some(stroke) = &style.stroke {
        push_stroke_attrs(&mut attrs, stroke);
    }
    if let Some(shadow) = &style.shadow {
        push_shadow_attrs(&mut attrs, shadow);
    }
    if style.padding_x != default.padding_x {
        attrs.push(("paddingX", format_f32(style.padding_x)));
    }
    if style.padding_y != default.padding_y {
        attrs.push(("paddingY", format_f32(style.padding_y)));
    }
    if style.radius != default.radius {
        attrs.push(("radius", format_f32(style.radius)));
    }
    if let Some(radius) = style.continuation_radius {
        attrs.push(("continuationRadius", format_f32(radius)));
    }
    if style.clearance != default.clearance {
        attrs.push(("clearance", format_f32(style.clearance)));
    }
    if style.metric_policy != default.metric_policy {
        attrs.push((
            "metricPolicy",
            background_metric_policy_str(style.metric_policy).to_owned(),
        ));
    }
    attrs
}

fn line_style_attrs(style: &LineStyle) -> Vec<(&'static str, String)> {
    let default = LineStyle::default();
    let mut attrs = Vec::new();
    if style.fill_color != default.fill_color {
        attrs.push(("color", format_color(style.fill_color)));
    }
    if let Some(stroke) = &style.stroke {
        push_stroke_attrs(&mut attrs, stroke);
    }
    if let Some(shadow) = &style.shadow {
        push_shadow_attrs(&mut attrs, shadow);
    }
    if style.thickness != default.thickness {
        attrs.push(("thickness", format_f32(style.thickness)));
    }
    match &style.pattern {
        LinePattern::Solid => {}
        LinePattern::Dashed {
            dash_length,
            gap_length,
        } => {
            attrs.push(("pattern", "dashed".to_string()));
            attrs.push(("dashLength", format_f32(*dash_length)));
            attrs.push(("gapLength", format_f32(*gap_length)));
        }
        LinePattern::Dotted { gap_length } => {
            attrs.push(("pattern", "dotted".to_string()));
            attrs.push(("gapLength", format_f32(*gap_length)));
        }
    }
    if style.clearance != default.clearance {
        attrs.push(("clearance", format_f32(style.clearance)));
    }
    attrs
}

fn ruby_tag(kind: RubyKind) -> &'static str {
    match kind {
        RubyKind::Pinyin => "ruby",
        RubyKind::Bopomofo => "bopomofo",
    }
}

fn ruby_style_attrs(style: &RubyStyle) -> Vec<(&'static str, String)> {
    let mut attrs = vec![("text", style.text.clone())];
    if !style.font_families.is_empty() {
        attrs.push(("font", style.font_families.join(", ")));
    }
    if let Some(locale) = &style.locale {
        attrs.push(("locale", locale.clone()));
    }
    attrs
}

fn decoration_tag(kind: DecorationKind) -> &'static str {
    match kind {
        DecorationKind::Emphasis => "emphasis",
        DecorationKind::Mourning => "mourning",
        DecorationKind::ProperNoun => "properNoun",
        DecorationKind::BookTitle => "bookTitle",
    }
}

fn inline_box_attrs(style: &InlineBoxStyle) -> Vec<(&'static str, String)> {
    let mut attrs = Vec::new();
    if style.start != 0.0 {
        attrs.push(("start", format_f32(style.start)));
    }
    if style.end != 0.0 {
        attrs.push(("end", format_f32(style.end)));
    }
    if style.spacing != InlineBoxSpacing::Narrow {
        attrs.push(("spacing", "source".to_string()));
    }
    attrs
}

fn push_stroke_attrs(attrs: &mut Vec<(&'static str, String)>, stroke: &StrokeStyle) {
    attrs.push(("strokeColor", format_color(stroke.stroke_color)));
    attrs.push(("strokeWidth", format_f32(stroke.stroke_width)));
}

fn push_shadow_attrs(attrs: &mut Vec<(&'static str, String)>, shadow: &ShadowStyle) {
    attrs.push(("shadowColor", format_color(shadow.shadow_color)));
    attrs.push(("shadowOffsetX", format_f32(shadow.shadow_offset_x)));
    attrs.push(("shadowOffsetY", format_f32(shadow.shadow_offset_y)));
    attrs.push(("shadowBlur", format_f32(shadow.shadow_blur)));
    attrs.push(("shadowWidth", format_f32(shadow.shadow_width)));
}

fn text_style_diff_attrs(
    desired: &TextStyle,
    inherited: &TextStyle,
) -> (Vec<(&'static str, String)>, Option<bool>) {
    let mut attrs = Vec::new();
    if desired.font_families != inherited.font_families {
        if desired.font_families.is_empty() {
            log::warn!("cannot clear font families in additive markup");
        } else {
            attrs.push(("font", desired.font_families.join(", ")));
        }
    }
    if desired.font_size != inherited.font_size {
        attrs.push(("size", format_f64(desired.font_size)));
    }
    if desired.locale != inherited.locale {
        attrs.push(("locale", desired.locale.clone()));
    }
    if desired.font_weight != inherited.font_weight {
        attrs.push(("weight", desired.font_weight.to_string()));
    }
    let italic_override = (desired.italic != inherited.italic).then_some(desired.italic);
    if desired.font_synthesis != inherited.font_synthesis {
        attrs.push((
            "fontSynthesis",
            font_synthesis_str(desired.font_synthesis).to_owned(),
        ));
    }
    if desired.baseline_shift != inherited.baseline_shift {
        attrs.push(("baseline", format_f32(desired.baseline_shift)));
    }
    if desired.inline_attachment != inherited.inline_attachment {
        attrs.push((
            "attach",
            inline_attachment_str(desired.inline_attachment).to_owned(),
        ));
    }
    if desired.fill_color != inherited.fill_color {
        attrs.push(("color", format_color(desired.fill_color)));
    }
    match (&desired.stroke, &inherited.stroke) {
        (Some(desired), None) => push_stroke_attrs(&mut attrs, desired),
        (Some(desired), Some(inherited)) => {
            if desired.stroke_color != inherited.stroke_color {
                attrs.push(("strokeColor", format_color(desired.stroke_color)));
            }
            if desired.stroke_width != inherited.stroke_width {
                attrs.push(("strokeWidth", format_f32(desired.stroke_width)));
            }
        }
        (None, Some(_)) => {
            log::warn!("cannot clear stroke in additive markup");
        }
        (None, None) => {}
    }
    match (&desired.shadow, &inherited.shadow) {
        (Some(desired), None) => push_shadow_attrs(&mut attrs, desired),
        (Some(desired), Some(inherited)) => {
            if desired.shadow_color != inherited.shadow_color {
                attrs.push(("shadowColor", format_color(desired.shadow_color)));
            }
            if desired.shadow_offset_x != inherited.shadow_offset_x {
                attrs.push(("shadowOffsetX", format_f32(desired.shadow_offset_x)));
            }
            if desired.shadow_offset_y != inherited.shadow_offset_y {
                attrs.push(("shadowOffsetY", format_f32(desired.shadow_offset_y)));
            }
            if desired.shadow_blur != inherited.shadow_blur {
                attrs.push(("shadowBlur", format_f32(desired.shadow_blur)));
            }
            if desired.shadow_width != inherited.shadow_width {
                attrs.push(("shadowWidth", format_f32(desired.shadow_width)));
            }
        }
        (None, Some(_)) => {
            log::warn!("cannot clear shadow in additive markup");
        }
        (None, None) => {}
    }
    (attrs, italic_override)
}

fn push_br(out: &mut String, style: &ParagraphStyleOverride) {
    let mut attrs = Vec::new();
    for (value, text, offset, clear) in [
        (
            &style.inline_ellipsis,
            "inlineEllipsis",
            "inlineEllipsisOffset",
            "clearInlineEllipsis",
        ),
        (
            &style.block_ellipsis,
            "blockEllipsis",
            "blockEllipsisOffset",
            "clearBlockEllipsis",
        ),
    ] {
        match value {
            Some(Some(marker)) => {
                attrs.push((text, marker.text.clone()));
                if marker.offset != 0.0 {
                    attrs.push((offset, format_f64(marker.offset)));
                }
            }
            Some(None) => attrs.push((clear, "true".to_owned())),
            None => {}
        }
    }
    if let Some(indent) = style.indent {
        attrs.push(("indent", first_line_indent_str(indent)));
    }
    if let Some(policy) = style.first_line_indent_policy {
        attrs.push((
            "firstLineIndentPolicy",
            first_line_indent_policy_str(policy),
        ));
    }
    if let Some(line_height) = style.line_height {
        attrs.push(("lineHeight", format_f32(line_height)));
    }
    if let Some(block_indent) = style.block_indent {
        attrs.push(("blockIndent", format_f32(block_indent)));
    }
    if let Some(alignment) = style.last_line_alignment {
        attrs.push(("align", paragraph_alignment_str(alignment).to_owned()));
    }
    if let Some(enabled) = style.line_length_grid {
        attrs.push(("lineLengthGrid", enabled.to_string()));
    }
    if let Some(alignment) = style.line_length_grid_body_alignment {
        attrs.push((
            "lineLengthGridBodyAlignment",
            match alignment {
                Some(alignment) => paragraph_alignment_str(alignment).to_owned(),
                None => "default".to_string(),
            },
        ));
    }
    if let Some(mode) = style.writing_mode {
        attrs.push(("writingMode", writing_mode_str(mode).to_owned()));
    }
    if let Some(mode) = style.white_space {
        attrs.push(("whiteSpace", white_space_str(mode).to_owned()));
    }
    if let Some(mode) = style.text_wrap {
        attrs.push(("textWrap", text_wrap_str(mode).to_owned()));
    }
    if let Some(tab_size) = style.tab_size {
        attrs.push(("tabSize", format_f32(tab_size)));
    }
    if let Some(mode) = style.ruby_line_height_mode {
        attrs.push(("rubyLineHeightMode", ruby_line_height_str(mode).to_owned()));
    }
    if let Some(clearance) = style.inline_object_minimum_clearance {
        attrs.push(("inlineObjectMinimumClearance", format_f32(clearance)));
    }
    if let Some(gap) = style.emphasis_dot_gap {
        attrs.push(("emphasisDotGap", format_f32(gap)));
    }
    push_self_closing_tag(out, "br", &attrs);
}

fn first_line_indent_str(indent: FirstLineIndent) -> String {
    match indent {
        FirstLineIndent::Auto => "auto".to_string(),
        FirstLineIndent::Fixed(count) => format_f64(count),
    }
}

fn first_line_indent_policy_str(policy: MeasureAdaptiveFirstLineIndent) -> String {
    format!(
        "{},{},{}",
        format_f64(policy.short_below_em),
        format_f64(policy.short_em),
        format_f64(policy.long_em)
    )
}

fn paragraph_alignment_str(alignment: ParagraphAlignment) -> &'static str {
    match alignment {
        ParagraphAlignment::Start => "start",
        ParagraphAlignment::Center => "center",
        ParagraphAlignment::End => "end",
    }
}

fn writing_mode_str(mode: WritingMode) -> &'static str {
    match mode {
        WritingMode::HorizontalTb => "horizontal-tb",
        WritingMode::VerticalRl => "vertical-rl",
    }
}

fn white_space_str(mode: WhiteSpaceMode) -> &'static str {
    match mode {
        WhiteSpaceMode::Collapse => "collapse",
        WhiteSpaceMode::PreserveBreaks => "preserve-breaks",
        WhiteSpaceMode::Preserve => "preserve",
        WhiteSpaceMode::BreakSpaces => "break-spaces",
    }
}

fn text_wrap_str(mode: TextWrapMode) -> &'static str {
    match mode {
        TextWrapMode::Wrap => "wrap",
        TextWrapMode::NoWrap => "no-wrap",
    }
}

fn ruby_line_height_str(mode: RubyLineHeightMode) -> &'static str {
    match mode {
        RubyLineHeightMode::PerLine => "per-line",
        RubyLineHeightMode::UniformParagraph => "uniform-paragraph",
    }
}

fn background_metric_policy_str(policy: BackgroundMetricPolicy) -> &'static str {
    match policy {
        BackgroundMetricPolicy::MarkedFaces => "marked-faces",
        BackgroundMetricPolicy::UniformTextStyle => "uniform-text-style",
        BackgroundMetricPolicy::UniformParagraphStyle => "uniform-paragraph-style",
    }
}

fn font_synthesis_str(value: FontSynthesis) -> &'static str {
    match value {
        FontSynthesis::None => "none",
        FontSynthesis::Weight => "weight",
        FontSynthesis::Style => "style",
        FontSynthesis::All => "all",
    }
}

fn inline_attachment_str(value: crate::parser::InlineAttachment) -> &'static str {
    match value {
        crate::parser::InlineAttachment::None => "none",
        crate::parser::InlineAttachment::Previous => "previous",
    }
}

fn push_start_tag(out: &mut String, name: &str, attrs: &[(&'static str, String)]) {
    out.push('[');
    out.push_str(name);
    push_attrs(out, attrs);
    out.push(']');
}

fn push_end_tag(out: &mut String, name: &str) {
    let _ = write!(out, "[/{name}]");
}

fn push_self_closing_tag(out: &mut String, name: &str, attrs: &[(&'static str, String)]) {
    out.push('[');
    out.push_str(name);
    push_attrs(out, attrs);
    out.push_str(" /]");
}

fn push_attrs(out: &mut String, attrs: &[(&'static str, String)]) {
    for (name, value) in attrs {
        out.push(' ');
        out.push_str(name);
        out.push('=');
        push_attr_value(
            out,
            value,
            matches!(*name, "inlineEllipsis" | "blockEllipsis"),
        );
    }
}

fn push_attr_value(out: &mut String, value: &str, marker_text: bool) {
    let needs_quote = value.is_empty()
        || value.chars().any(|ch| {
            ch.is_whitespace() || matches!(ch, '[' | ']' | '=' | '/' | '\'' | '"' | '\\')
        });
    if !needs_quote {
        out.push_str(value);
        return;
    }
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' if marker_text => out.push_str("\\r"),
            '\n' if marker_text => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out.push('"');
}

fn push_escaped_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '[' => out.push_str("[["),
            ']' => out.push_str("]]"),
            _ => out.push(ch),
        }
    }
}

fn format_color(color: Color) -> String {
    let hex = color.to_string();
    if hex.parse::<Color>().ok() == Some(color) {
        return hex;
    }
    format!(
        "color(srgb {} {} {} / {})",
        color.r, color.g, color.b, color.a
    )
}

fn format_f32(value: f32) -> String {
    value.to_string()
}

fn format_f64(value: f64) -> String {
    value.to_string()
}
