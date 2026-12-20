#![cfg(feature = "editing")]

use huozi::{
    FontSource, Huozi,
    editing::{
        RichDocument, RichTextEditor, ScopeKey, StyleState, StyleValueState, TextStyleField,
    },
    layout::{ColorSpace, LayoutStyle, LineLengthGrid, RichTextLayoutOutput},
    parser::{InlineScopeKind, LineStyle, Segment, TextStyle},
};
use tiqian::core::geometry::{ScalarOffset, scalar_offset, text_range};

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
        box_width: Some(420.0),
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

#[test]
fn set_document_preserves_layout_style_and_clamps_selection() {
    let mut huozi = engine();
    let initial = TextStyle::default();
    let first = parse_document(&huozi, "abc[br /]def", &initial);
    let mut editor = RichTextEditor::from_document(first);
    let style = LayoutStyle {
        box_height: Some(500.0),
        ..no_grid_layout()
    };
    editor.set_layout_style(style.clone());
    editor.select_range(&mut huozi, text_range(2, 7));
    let generation_before = editor.generation();
    let revision_before = editor.document_revision();

    let second = parse_document(&huozi, "xy[br /]z", &initial);
    editor.set_document(second);
    assert_eq!(editor.layout_style(), &style);
    assert_eq!(editor.document().paragraphs.len(), 2);
    assert_eq!(editor.selection().text_range(), text_range(2, 4));
    assert_eq!(editor.active_paragraph_index(), 1);
    assert_ne!(editor.generation(), generation_before);
    assert_eq!(editor.document_revision(), revision_before + 1);

    {
        let view = editor.layout(&mut huozi);
        assert_eq!(view.paragraph_count(), 2);
        assert_eq!(view.text(), "z");
        assert_eq!(
            view.paragraph_y_offset(1),
            Some(view.paragraph_height_at(0).unwrap())
        );
    }

    editor.move_to_text_end(&mut huozi);
    let revision_after_move = editor.document_revision();
    assert_eq!(revision_after_move, revision_before + 1);
    editor.insert_or_replace_selection(&mut huozi, "!");
    assert_eq!(editor.document_revision(), revision_after_move + 1);
}

#[test]
fn style_commands_relayout_target_paragraph_and_keep_others() {
    let mut huozi = engine();
    let initial = TextStyle::default();
    let document = parse_document(&huozi, "abc[br /]def[br /]ghi", &initial);
    let mut editor = RichTextEditor::from_document(document);
    editor.set_layout_style(no_grid_layout());
    let generation_before = editor.generation();
    let height0;
    let height1;
    let height2;
    {
        let view = editor.layout(&mut huozi);
        height0 = view.paragraph_height_at(0).unwrap();
        height1 = view.paragraph_height_at(1).unwrap();
        height2 = view.paragraph_height_at(2).unwrap();
    }
    editor.select_range(&mut huozi, text_range(4, 7));
    let revision_before = editor.document_revision();
    assert!(editor.update_text_style(&mut huozi, |style| style.font_size = 64.0));
    assert_eq!(editor.document_revision(), revision_before + 1);
    assert_eq!(
        editor.text_style_value_state(|style| style.font_size),
        StyleValueState::Active(64.0)
    );
    assert_ne!(editor.generation(), generation_before);
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(view.paragraph_height_at(0).unwrap(), height0);
        assert_eq!(view.paragraph_height_at(2).unwrap(), height2);
        assert!(view.paragraph_height_at(1).unwrap() > height1);
    }
    let expected = {
        let mut fresh = RichTextEditor::from_document(editor.document().clone());
        fresh.set_layout_style(no_grid_layout());
        fresh
            .layout(&mut huozi)
            .render(&mut huozi, ColorSpace::SRGB)
    };
    let actual = editor
        .layout(&mut huozi)
        .render(&mut huozi, ColorSpace::SRGB);
    assert_outputs_equal(&expected, &actual, "style render");
}

#[test]
fn cross_paragraph_style_commands_and_collapsed_targets() {
    let mut huozi = engine();
    let initial = TextStyle::default();
    let document = parse_document(&huozi, "abc[br /]def", &initial);
    let mut editor = RichTextEditor::from_document(document);
    editor.set_layout_style(no_grid_layout());

    editor.move_to_offset(&mut huozi, scalar_offset(1));
    assert!(!editor.update_text_style(&mut huozi, |style| style.italic = true));
    assert_eq!(
        editor.text_style_state(|style| style.italic),
        StyleState::Disabled
    );
    assert_eq!(
        editor.scope_state(ScopeKey::Underline),
        StyleState::Disabled
    );
    let revision = editor.document_revision();
    assert!(!editor.clear_text_style(&mut huozi));
    assert_eq!(editor.document_revision(), revision);

    editor.select_range(&mut huozi, text_range(1, 6));
    assert!(editor.update_text_style(&mut huozi, |style| style.font_weight = 700));
    assert_eq!(
        editor.text_style_state(|style| style.font_weight >= 700),
        StyleState::Active
    );
    assert!(editor.set_scope(&mut huozi, InlineScopeKind::Underline(LineStyle::default())));
    assert_eq!(editor.scope_state(ScopeKey::Underline), StyleState::Active);
    assert_eq!(editor.document().paragraphs[0].style_runs.len(), 1);
    assert_eq!(editor.document().paragraphs[1].style_runs.len(), 1);
    assert_eq!(editor.document().paragraphs[0].spans.len(), 1);
    assert_eq!(editor.document().paragraphs[1].spans.len(), 1);

    let markup = editor.document().to_markup();
    let expected = {
        let mut fresh = RichTextEditor::from_document(parse_document(&huozi, &markup, &initial));
        fresh.set_layout_style(no_grid_layout());
        fresh
            .layout(&mut huozi)
            .render(&mut huozi, ColorSpace::SRGB)
    };
    let actual = editor
        .layout(&mut huozi)
        .render(&mut huozi, ColorSpace::SRGB);
    assert_outputs_equal(&expected, &actual, "markup roundtrip render");

    editor.move_to_offset(&mut huozi, scalar_offset(2));
    assert_eq!(editor.scope_state(ScopeKey::Underline), StyleState::Active);
    assert!(editor.toggle_scope(&mut huozi, InlineScopeKind::Underline(LineStyle::default())));
    assert_eq!(
        editor.scope_state(ScopeKey::Underline),
        StyleState::Inactive
    );
    assert_eq!(
        editor.text_style_state(|style| style.font_weight >= 700),
        StyleState::Active
    );

    editor.select_range(&mut huozi, text_range(1, 6));
    assert!(editor.clear_text_style_field(&mut huozi, TextStyleField::FontWeight));
    assert_eq!(
        editor.text_style_state(|style| style.font_weight >= 700),
        StyleState::Inactive
    );
    editor.clear_text_style(&mut huozi);
}

#[test]
fn clear_local_formatting_clears_text_styles_and_scopes() {
    let mut huozi = engine();
    let initial = TextStyle::default();
    let document = parse_document(
        &huozi,
        "[weight=700]ab[/weight][underline]cd[/underline]ef",
        &initial,
    );
    let mut editor = RichTextEditor::from_document(document);
    editor.set_layout_style(no_grid_layout());
    editor.select_range(&mut huozi, text_range(0, 6));
    assert!(editor.update_text_style(&mut huozi, |style| {
        style.fill_color = csscolorparser::Color::from_rgba8(220, 38, 38, 255);
    }));
    let revision = editor.document_revision();
    assert!(editor.has_local_formatting());
    assert!(editor.clear_local_formatting(&mut huozi));
    assert_eq!(editor.document_revision(), revision + 1);
    assert!(!editor.has_local_formatting());
    assert!(editor.document().paragraphs[0].style_runs.is_empty());
    assert!(editor.document().paragraphs[0].spans.is_empty());
    assert_eq!(
        editor.text_style_state(|style| style.font_weight >= 700),
        StyleState::Inactive
    );
    assert_eq!(
        editor.scope_state(ScopeKey::Underline),
        StyleState::Inactive
    );
    let markup = editor.document().to_markup();
    assert_eq!(markup, "abcdef");

    editor.select_range(&mut huozi, text_range(0, 4));
    assert!(editor.set_scope(&mut huozi, InlineScopeKind::Underline(LineStyle::default())));
    editor.move_to_offset(&mut huozi, scalar_offset(2));
    assert!(editor.clear_local_formatting(&mut huozi));
    assert!(editor.document().paragraphs[0].style_runs.is_empty());
    assert!(editor.document().paragraphs[0].spans.is_empty());
    assert!(!editor.has_local_formatting());
}

#[test]
fn clearing_text_preserves_disjoint_scopes_and_skips_unchanged_commands() {
    let mut huozi = engine();
    let initial = TextStyle::default();
    let document = parse_document(&huozi, "[bold]甲[/bold][link target=x]乙[/link]", &initial);
    let mut editor = RichTextEditor::from_document(document);
    editor.select_range(&mut huozi, text_range(0, 1));
    assert!(editor.clear_local_formatting(&mut huozi));
    assert_eq!(editor.document().to_markup(), "甲[link target=x]乙[/link]");
    let revision = editor.document_revision();
    let generation = editor.generation();
    assert!(!editor.clear_text_style_field(&mut huozi, TextStyleField::Italic));
    assert!(!editor.update_text_style(&mut huozi, |style| style.font_size = initial.font_size));
    assert_eq!(editor.document_revision(), revision);
    assert_eq!(editor.generation(), generation);
}

#[test]
fn render_and_markup_match_after_sparse_code_style_clear() {
    let mut huozi = engine();
    let initial = TextStyle::default();
    let document = parse_document(&huozi, "[code font=\"monospace\"]abcd[/code]ef", &initial);
    let mut editor = RichTextEditor::from_document(document);
    editor.set_layout_style(no_grid_layout());
    editor.select_range(&mut huozi, text_range(1, 3));
    assert!(editor.update_text_style(&mut huozi, |style| {
        style.font_size = 48.0;
        style.italic = true;
    }));
    assert!(editor.clear_text_style(&mut huozi));
    assert!(editor.document().paragraphs[0].style_runs.is_empty());
    editor.select_range(&mut huozi, text_range(1, 3));
    assert_eq!(
        editor.text_style_value_state(|style| {
            (style.font_families.clone(), style.font_size, style.italic)
        }),
        StyleValueState::Active((vec!["monospace".to_string()], 32.0, false))
    );

    let markup = editor.document().to_markup();
    let expected = {
        let mut fresh = RichTextEditor::from_document(parse_document(&huozi, &markup, &initial));
        fresh.set_layout_style(no_grid_layout());
        fresh
            .layout(&mut huozi)
            .render(&mut huozi, ColorSpace::SRGB)
    };
    let actual = editor
        .layout(&mut huozi)
        .render(&mut huozi, ColorSpace::SRGB);
    assert_outputs_equal(&expected, &actual, "sparse code clear");
    assert_eq!(editor.selection().focus().offset(), ScalarOffset::new(3));
}
