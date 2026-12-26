#![cfg(feature = "editing")]

use huozi::{
    FontSource, Huozi,
    editing::{RichDocument, RichParagraph, RichSpan},
    layout::{ColorSpace, LayoutStyle, LineLengthGrid, RichTextLayoutOutput},
    parser::{InlineScopeKind, Segment, TextStyle},
};
use tiqian::core::geometry::text_range;

const TEST_FONT: &[u8] = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");

fn engine() -> Huozi {
    Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap()
}

fn parse_document(huozi: &Huozi, markup: &str, initial_style: &TextStyle) -> RichDocument {
    let parsed = huozi
        .parse_text(&vec![Segment::dummy(markup)], initial_style, None)
        .unwrap();
    RichDocument::from_parsed_text(&parsed, initial_style)
}

fn no_grid_layout() -> LayoutStyle {
    LayoutStyle {
        line_length_grid: LineLengthGrid::with_enabled(false),
        ..LayoutStyle::default()
    }
}

fn assert_outputs_equal(
    expected: &RichTextLayoutOutput,
    actual: &RichTextLayoutOutput,
    context: &str,
) {
    assert_eq!(expected.width, actual.width, "{context}: width");
    assert_eq!(expected.height, actual.height, "{context}: height");
    assert_eq!(
        expected.segment_glyph_spans.len(),
        actual.segment_glyph_spans.len(),
        "{context}: spans"
    );
    assert_eq!(
        expected.interactions, actual.interactions,
        "{context}: interactions"
    );
    assert_eq!(
        expected.glyphs.len(),
        actual.glyphs.len(),
        "{context}: glyph count"
    );
    assert_eq!(
        format!("{:?}", expected.glyphs),
        format!("{:?}", actual.glyphs),
        "{context}: glyph output"
    );
}

const FULL_SAMPLE: &str = r##"甲[span font="Inter Variable, Source Han Sans SC" size=27.5 weight=700 fontSynthesis=style locale=zh-Hans baseline=-2 attach=previous color="rgba(18, 52, 86, 1)" strokeColor="rgba(154, 188, 222, 1)" strokeWidth=1.5 shadowColor="rgba(17, 34, 51, 0.5)" shadowOffsetX=1 shadowOffsetY=1.5 shadowBlur=2 shadowWidth=1]样[/span][italic]斜[/italic][background color="#FFF3BF" strokeColor="#0EA5E9" strokeWidth=1 shadowColor="#00000099" shadowOffsetX=2 shadowOffsetY=2 shadowBlur=2 shadowWidth=1 paddingX=6 paddingY=2 radius=8 continuationRadius=4 clearance=1 metricPolicy=uniform-text-style]背[underline color="#1677FF" thickness=1.5 pattern=dashed dashLength=3 gapLength=2 strokeColor="#0EA5E9" strokeWidth=1 shadowColor="#00000099" shadowOffsetX=1 shadowOffsetY=1 shadowBlur=2 shadowWidth=1 clearance=0.5]下[/underline][/background][lineThrough color="#666666" thickness=2 pattern=dotted gapLength=2]删[/lineThrough][ruby text="tí qiàn" font="Inter Variable, Source Han Sans SC" locale=zh-Hans]提椠[/ruby][bopomofo text="ㄊㄧˊ"]提[/bopomofo][emphasis]重[/emphasis][mourning]亡[/mourning][properNoun]专[/properNoun][bookTitle]书[/bookTitle][link id="l1" target="https://example.com/a?x=1&y=2"]链[/link][technical]技[/technical][code font="Fira Code" color="#1E1E23" paddingX=4 paddingY=2 radius=3]码[/code][noAutoSpace]排[/noAutoSpace][box start=2 end=3 spacing=source]盒[/box][object id="obj" alt="图\"标" width=16 ascent=12 descent=4 /]尾[[方括号]][br indent=2 firstLineIndentPolicy="10,1,3" lineHeight=36 blockIndent=1 align=center lineLengthGrid=false lineLengthGridBodyAlignment=default writingMode=vertical-rl whiteSpace=preserve textWrap=no-wrap tabSize=4 rubyLineHeightMode=uniform-paragraph inlineObjectMinimumClearance=0.3 emphasisDotGap=0.4 /]第二段[br /][br /]末段"##;

#[test]
fn markup_round_trips_ellipsis_inheritance_clear_and_empty_text() {
    let huozi = engine();
    let style = TextStyle::default();
    let source = r#"甲<br inlineEllipsisOffset=-2.5 inlineEllipsis='中 "[]" \\ …' blockEllipsis=none blockEllipsisOffset=12 />乙<br />丙<br clearInlineEllipsis=true blockEllipsis="" />丁<br inlineEllipsis=false clearBlockEllipsis=true />"#;
    let parsed = huozi
        .parse_text_with::<'<', '>'>(&vec![Segment::dummy(source)], &style, None)
        .unwrap();
    let doc = RichDocument::from_parsed_text(&parsed, &style);
    let p = &doc.paragraphs;
    assert_eq!(5, p.len());
    assert_eq!(None, p[0].paragraph_style.inline_ellipsis);
    assert_eq!(None, p[0].paragraph_style.block_ellipsis);
    assert_eq!(p[1].paragraph_style, p[2].paragraph_style);
    let marker = p[1]
        .paragraph_style
        .inline_ellipsis
        .as_ref()
        .unwrap()
        .as_ref()
        .unwrap();
    assert_eq!(r#"中 "[]" \ …"#, marker.text);
    assert_eq!(-2.5, marker.offset);
    assert_eq!(Some(None), p[3].paragraph_style.inline_ellipsis);
    assert_eq!(
        Some(Some(huozi::layout::Ellipsis::new(""))),
        p[3].paragraph_style.block_ellipsis
    );
    assert_eq!(
        Some(Some(huozi::layout::Ellipsis::new("false"))),
        p[4].paragraph_style.inline_ellipsis
    );
    assert_eq!(Some(None), p[4].paragraph_style.block_ellipsis);
    let markup = doc.to_markup();
    assert!(markup.contains("inlineEllipsisOffset=-2.5"), "{markup}");
    assert!(markup.contains("blockEllipsisOffset=12"));
    assert!(markup.contains("clearInlineEllipsis=true"));
    assert!(markup.contains("clearBlockEllipsis=true"));
    assert!(markup.contains("blockEllipsis=\"\""));
    let reparsed = parse_document(&huozi, &markup, &style);
    assert_eq!(doc, reparsed);
    assert_eq!(markup, reparsed.to_markup());
}

#[test]
fn markup_round_trips_marker_line_breaks_without_breaking_the_tag() {
    let huozi = engine();
    let style = TextStyle::default();
    let mut doc = parse_document(&huozi, "甲[br /]乙", &style);
    doc.paragraphs[1].paragraph_style.block_ellipsis =
        Some(Some(huozi::layout::Ellipsis::new("…\r\n展开\\n")));
    let markup = doc.to_markup();
    assert!(!markup.contains(['\r', '\n']), "{markup}");
    assert_eq!(doc, parse_document(&huozi, &markup, &style));
}

#[test]
fn markup_round_trips_full_sample_and_is_stable() {
    let huozi = engine();
    let initial_style = TextStyle::default();
    let document = parse_document(&huozi, FULL_SAMPLE, &initial_style);
    assert_eq!(document.paragraphs.len(), 4);
    assert_eq!(
        document.paragraphs[0].text,
        "甲样斜背下删提椠提重亡专书链技码排盒图\"标尾[方括号]"
    );

    let markup = document.to_markup();
    let reparsed = parse_document(&huozi, &markup, &initial_style);
    assert_eq!(document, reparsed, "markup:\n{markup}");
    assert_eq!(markup, reparsed.to_markup(), "canonical markup is stable");
}

#[test]
fn markup_round_trips_with_custom_initial_style() {
    let huozi = engine();
    let initial_style = TextStyle {
        font_families: vec!["Source Han Sans SC".to_string()],
        font_size: 18.0,
        font_weight: 600,
        italic: true,
        fill_color: csscolorparser::Color::from_rgba8(30, 41, 59, 255),
        ..TextStyle::default()
    };
    let sample = "甲[span weight=400 color=#DC2626]乙[/span][code]丙[/code][italic italic=false]斜[/italic][br indent=auto lineLengthGridBodyAlignment=center /]戊";
    let document = parse_document(&huozi, sample, &initial_style);
    let markup = document.to_markup();
    assert!(markup.contains("italic=false"));
    let reparsed = parse_document(&huozi, &markup, &initial_style);
    assert_eq!(document, reparsed, "markup:\n{markup}");
    assert_eq!(markup, reparsed.to_markup());
}

#[test]
fn markup_preserves_code_text_style_without_affecting_background() {
    let huozi = engine();
    let initial_style = TextStyle::default();
    let sample = "[span color=#DC2626 weight=700]外[code]码[/code]后[/span][italic][code]斜码[/code][/italic][code color=#1E1E23]自带色[/code][span strokeColor=#112233 strokeWidth=2]描边[code]描边码[/code][/span]";
    let document = parse_document(&huozi, sample, &initial_style);
    let markup = document.to_markup();
    let reparsed = parse_document(&huozi, &markup, &initial_style);
    assert_eq!(document, reparsed, "markup:\n{markup}");
    assert_eq!(markup, reparsed.to_markup());

    let italic_base = TextStyle {
        italic: true,
        ..TextStyle::default()
    };
    let italic_document = parse_document(&huozi, "[code]基斜[/code]", &italic_base);
    let italic_markup = italic_document.to_markup();
    assert_eq!(
        italic_document,
        parse_document(&huozi, &italic_markup, &italic_base),
        "markup:\n{italic_markup}"
    );
}

#[test]
fn markup_splits_runs_without_clear_tags() {
    let huozi = engine();
    let initial_style = TextStyle::default();
    let document = parse_document(
        &huozi,
        "[weight=700]ab[/weight]c[weight=700]de[/weight]",
        &initial_style,
    );
    let markup = document.to_markup();
    assert_eq!(
        markup,
        "[span weight=700]ab[/span]c[span weight=700]de[/span]"
    );
    assert!(!markup.contains("=400"));
    assert!(!markup.contains("italic=false"));
    assert_eq!(document, parse_document(&huozi, &markup, &initial_style));
}

#[test]
fn markup_escapes_text_and_attribute_values() {
    let huozi = engine();
    let initial_style = TextStyle::default();
    let sample = r##"前[[甲]]中[link id="a\"b\\c" target="https://example.com/?q=\"x\"&b=\\y"]链[/link][ruby text="a \"b\" \\ c" locale="zh-Hans"]注[/ruby][object alt="图\"片\\名" width=10 ascent=8 descent=2 /]后
换行"##;
    let document = parse_document(&huozi, sample, &initial_style);
    let markup = document.to_markup();
    assert!(markup.contains("[[甲]]"));
    assert!(markup.contains(r#"id="a\"b\\c""#));
    assert!(markup.contains(r#"alt="图\"片\\名""#));
    assert_eq!(document, parse_document(&huozi, &markup, &initial_style));
    assert_eq!(
        markup,
        parse_document(&huozi, &markup, &initial_style).to_markup()
    );
}

#[test]
fn markup_layout_matches_parsed_source() {
    let mut huozi = engine();
    let initial_style = TextStyle::default();
    let sample = "甲[span font=\"Source Han Sans SC\" size=24 weight=700 color=#112233]乙丙[/span][background color=\"#FFF3BF\" paddingX=4 paddingY=2 radius=3]背景[underline color=\"#1677FF\"]下划[/underline][/background][ruby text=\"zhù yīn\"]注音[/ruby][link target=\"https://example.com\"]链接[/link][object alt=\"图\" width=18 ascent=13 descent=4 /]尾[br indent=2 lineHeight=40 align=center /]第二段[br /]第三段";
    let document = parse_document(&huozi, sample, &initial_style);
    let markup = document.to_markup();
    let layout_style = LayoutStyle {
        box_width: Some(360.0),
        ..no_grid_layout()
    };
    let original = huozi
        .layout_parse(
            &vec![Segment::dummy(sample)],
            &layout_style,
            &initial_style,
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    let roundtrip = huozi
        .layout_parse(
            &vec![Segment::dummy(&markup)],
            &layout_style,
            &initial_style,
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert_outputs_equal(&original, &roundtrip, "markup layout");
}

#[test]
fn markup_round_trips_empty_document_and_trailing_empty_paragraph() {
    let huozi = engine();
    let initial_style = TextStyle::default();
    let empty = RichDocument::new(initial_style.clone());
    assert_eq!(empty.to_markup(), "");
    assert_eq!(empty, parse_document(&huozi, "", &initial_style));

    let trailing = parse_document(&huozi, "甲[br /]", &initial_style);
    let markup = trailing.to_markup();
    assert_eq!(markup, "甲[br /]");
    assert_eq!(trailing, parse_document(&huozi, &markup, &initial_style));
    assert_eq!(
        markup,
        parse_document(&huozi, &markup, &initial_style).to_markup()
    );
}

#[test]
fn sparse_code_preserves_text_color_when_background_differs() {
    use huozi::parser::{BackgroundStyle, InlineCodeStyle};
    let mut huozi = engine();
    let initial = TextStyle::default();
    let mut document = RichDocument::new(initial.clone());
    document.paragraphs[0].text = "代码".to_string();
    document.set_scope_range(
        text_range(0, 2),
        InlineScopeKind::InlineCode(InlineCodeStyle {
            text_style: initial.clone(),
            background: BackgroundStyle {
                fill_color: "#123456".parse().unwrap(),
                ..BackgroundStyle::default()
            },
        }),
    );
    let markup = document.to_markup();
    let reparsed = parse_document(&huozi, &markup, &initial);
    assert_eq!(
        reparsed.paragraphs[0].style_runs[0].style.fill_color,
        initial.fill_color
    );
    assert_eq!(reparsed.to_markup(), markup);
    let render = |huozi: &mut Huozi, document: RichDocument| {
        let mut editor = huozi::editing::RichTextEditor::from_document(document);
        editor.set_layout_style(no_grid_layout());
        editor.layout(huozi).render(huozi, ColorSpace::SRGB)
    };
    let expected = render(&mut huozi, document);
    let actual = render(&mut huozi, reparsed);
    assert_outputs_equal(&expected, &actual, "sparse code colors");
}

#[test]
fn markup_ignores_crossing_spans() {
    let document = RichDocument {
        initial_text_style: TextStyle::default(),
        paragraphs: vec![RichParagraph {
            text: "abcd".to_string(),
            spans: vec![
                RichSpan {
                    range: text_range(0, 3),
                    kind: InlineScopeKind::AutoSpaceSuppressed,
                    order: 0,
                },
                RichSpan {
                    range: text_range(2, 4),
                    kind: InlineScopeKind::Technical,
                    order: 1,
                },
            ],
            ..RichParagraph::default()
        }],
    };
    let markup = document.to_markup();
    assert_eq!(markup, "[noAutoSpace]abc[/noAutoSpace]d");
    let reparsed = parse_document(&engine(), &markup, &TextStyle::default());
    assert_eq!(reparsed.paragraphs[0].spans.len(), 1);
    assert_eq!(reparsed.paragraphs[0].spans[0].range, text_range(0, 3));
}
