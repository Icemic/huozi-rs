#![cfg(feature = "editing")]

use csscolorparser::Color;
use huozi::{
    FontSource, Huozi,
    editing::{
        RichDocument, RichInlineObject, RichParagraph, ScopeKey, StyleState, StyleValueState,
        TextStyleField,
    },
    parser::{
        BackgroundStyle, DecorationKind, InlineObjectBoundary, InlineScopeKind, LineStyle,
        RubyKind, RubyStyle, Segment, TextStyle,
    },
};
use tiqian::core::geometry::{ScalarOffset, text_range};

const TEST_FONT: &[u8] = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");

fn parse_document(huozi: &Huozi, markup: &str, initial_style: &TextStyle) -> RichDocument {
    let parsed = huozi
        .parse_text(&vec![Segment::dummy(markup)], initial_style, None)
        .unwrap();
    RichDocument::from_parsed_text(&parsed, initial_style)
}

fn assert_laminar(paragraph: &RichParagraph) {
    for (index, left) in paragraph.spans.iter().enumerate() {
        for right in paragraph.spans.iter().skip(index + 1) {
            let ls = left.range.start().value();
            let le = left.range.end().value();
            let rs = right.range.start().value();
            let re = right.range.end().value();
            let disjoint = le <= rs || re <= ls;
            let left_contains = ls <= rs && re <= le;
            let right_contains = rs <= ls && le <= re;
            assert!(
                disjoint || left_contains || right_contains,
                "crossing spans {:?} and {:?}",
                left.range,
                right.range
            );
        }
    }
}

fn object(range: tiqian::core::geometry::TextRange, id: &str) -> RichInlineObject {
    RichInlineObject {
        range,
        id: Some(id.to_string()),
        width: 16.0,
        ascent: 12.0,
        descent: 4.0,
        leading_boundary: InlineObjectBoundary::Fixed,
        trailing_boundary: InlineObjectBoundary::Fixed,
    }
}

#[test]
fn text_style_set_clear_and_merge() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "abcdef", &initial);

    assert_eq!(
        document.update_text_style_range(text_range(1, 4), |style| style.font_weight = 700),
        vec![0]
    );
    assert_eq!(
        document.text_style_state(text_range(1, 4), |style| style.font_weight >= 700),
        StyleState::Active
    );
    assert_eq!(
        document.text_style_value_state(text_range(1, 4), |style| style.font_weight),
        StyleValueState::Active(700)
    );
    assert_eq!(
        document.text_style_state(text_range(0, 1), |style| style.font_weight >= 700),
        StyleState::Inactive
    );

    document.update_text_style_range(text_range(1, 4), |style| style.italic = true);
    assert_eq!(document.paragraphs[0].style_runs.len(), 1);
    assert_eq!(
        document.text_style_value_state(text_range(1, 4), |style| {
            (style.font_weight, style.italic)
        }),
        StyleValueState::Active((700, true))
    );

    document.clear_text_style_field_range(text_range(2, 3), TextStyleField::FontWeight);
    assert_eq!(document.paragraphs[0].style_runs.len(), 3);
    assert_eq!(
        document.text_style_value_state(text_range(2, 3), |style| {
            (style.font_weight, style.italic)
        }),
        StyleValueState::Active((400, true))
    );
    assert_eq!(
        document.text_style_state(text_range(1, 2), |style| style.font_weight >= 700),
        StyleState::Active
    );

    document.clear_text_style_range(text_range(1, 4));
    assert!(document.paragraphs[0].style_runs.is_empty());
    assert_eq!(
        document.text_style_state(text_range(1, 4), |style| style.italic),
        StyleState::Inactive
    );
    assert_eq!(
        document.clear_text_style_range(text_range(2, 2)),
        Vec::<usize>::new()
    );
    assert_eq!(
        document.text_style_state(text_range(2, 2), |style| style.italic),
        StyleState::Disabled
    );

    document.update_text_style_range(text_range(1, 2), |style| style.font_weight = 700);
    document.update_text_style_range(text_range(2, 4), |style| style.font_weight = 700);
    assert_eq!(document.paragraphs[0].style_runs.len(), 1);
    assert_eq!(document.paragraphs[0].style_runs[0].range, text_range(1, 4));

    let bold_base = TextStyle {
        font_weight: 700,
        italic: true,
        ..TextStyle::default()
    };
    let mut custom = parse_document(&huozi, "甲乙丙", &bold_base);
    custom.update_text_style_range(text_range(0, 3), |style| style.font_weight = 400);
    custom.clear_text_style_field_range(text_range(0, 3), TextStyleField::FontWeight);
    assert!(custom.paragraphs[0].style_runs.is_empty());
    assert_eq!(
        custom.text_style_value_state(text_range(0, 3), |style| style.font_weight),
        StyleValueState::Active(700)
    );
}

#[test]
fn text_style_clear_inside_inline_code_restores_code_inheritance() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "[code font=\"monospace\"]abc[/code]d", &initial);
    document.update_text_style_range(text_range(1, 2), |style| {
        style.font_size = 40.0;
        style.italic = true;
    });
    document.clear_text_style_range(text_range(1, 2));
    assert_eq!(
        document.text_style_value_state(text_range(1, 2), |style| {
            (style.font_families.clone(), style.font_size, style.italic)
        }),
        StyleValueState::Active((vec!["monospace".to_string()], 32.0, false,))
    );
    assert_eq!(
        document.text_style_value_state(text_range(0, 3), |style| { style.font_families.clone() }),
        StyleValueState::Active(vec!["monospace".to_string()])
    );
    document.clear_text_style_field_range(text_range(0, 3), TextStyleField::FontFamilies);
    assert!(document.paragraphs[0].style_runs.is_empty());
    assert_eq!(
        document.text_style_value_state(text_range(0, 1), |style| { style.font_families.clone() }),
        StyleValueState::Active(vec!["monospace".to_string()])
    );
}

#[test]
fn scope_add_replace_remove_split_and_preserve_unrelated() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "abcdefgh", &initial);
    document.paragraphs[0]
        .objects
        .push(object(text_range(6, 7), "obj"));
    let original_objects = document.paragraphs[0].objects.clone();

    let underline = InlineScopeKind::Underline(LineStyle {
        fill_color: Color::from_rgba8(22, 119, 255, 255),
        ..LineStyle::default()
    });
    assert_eq!(
        document.set_scope_range(text_range(1, 7), underline.clone()),
        vec![0]
    );
    let background = InlineScopeKind::Background(BackgroundStyle {
        fill_color: Color::from_rgba8(255, 243, 191, 255),
        padding_x: 2.0,
        ..BackgroundStyle::default()
    });
    document.set_scope_range(text_range(3, 5), background);
    assert_eq!(
        document.scope_value_state(text_range(1, 7), ScopeKey::Underline, |kind| {
            match kind {
                InlineScopeKind::Underline(style) => style.clone(),
                _ => panic!("underline key mismatch"),
            }
        }),
        StyleValueState::Active(LineStyle {
            fill_color: Color::from_rgba8(22, 119, 255, 255),
            ..LineStyle::default()
        })
    );
    assert_eq!(
        document.scope_state(text_range(3, 5), ScopeKey::Background),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(1, 7), ScopeKey::Background),
        StyleState::Mixed
    );

    document.set_scope_range(text_range(4, 9), InlineScopeKind::Technical);
    assert_laminar(&document.paragraphs[0]);
    assert_eq!(
        document.scope_state(text_range(1, 7), ScopeKey::Underline),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(3, 5), ScopeKey::Background),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(2, 8), ScopeKey::Technical),
        StyleState::Mixed
    );

    document.remove_scope_range(text_range(2, 6), ScopeKey::Underline);
    assert_laminar(&document.paragraphs[0]);
    assert_eq!(
        document.scope_state(text_range(1, 2), ScopeKey::Underline),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(2, 6), ScopeKey::Underline),
        StyleState::Inactive
    );
    assert_eq!(
        document.scope_state(text_range(6, 7), ScopeKey::Underline),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(4, 9), ScopeKey::Technical),
        StyleState::Active
    );
    assert_eq!(document.paragraphs[0].objects, original_objects);

    document.set_scope_range(
        text_range(2, 5),
        InlineScopeKind::Link {
            id: Some("a".to_string()),
            target: "https://a.example".to_string(),
        },
    );
    document.set_scope_range(
        text_range(3, 4),
        InlineScopeKind::Link {
            id: Some("b".to_string()),
            target: "https://b.example".to_string(),
        },
    );
    assert_eq!(
        document.scope_state(text_range(2, 5), ScopeKey::Link),
        StyleState::Active
    );
    assert_eq!(
        document.scope_value_state(text_range(2, 5), ScopeKey::Link, |kind| match kind {
            InlineScopeKind::Link { target, .. } => target.clone(),
            _ => panic!("link key mismatch"),
        }),
        StyleValueState::Mixed
    );
    assert_eq!(
        document.scope_value_state(text_range(3, 4), ScopeKey::Link, |kind| match kind {
            InlineScopeKind::Link { id, target } => (id.clone(), target.clone()),
            _ => panic!("link key mismatch"),
        }),
        StyleValueState::Active((Some("b".to_string()), "https://b.example".to_string()))
    );
    document.remove_scope_range(text_range(2, 5), ScopeKey::Link);
    assert_eq!(
        document.scope_state(text_range(0, 8), ScopeKey::Link),
        StyleState::Inactive
    );
    assert_eq!(document.paragraphs[0].objects, original_objects);
    assert_laminar(&document.paragraphs[0]);
}

#[test]
fn scope_commands_split_across_paragraphs_without_touching_separators() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "abc[br /]defg", &initial);
    let affected = document.set_scope_range(text_range(1, 6), InlineScopeKind::AutoSpaceSuppressed);
    assert_eq!(affected, vec![0, 1]);
    assert_eq!(document.paragraphs[0].spans.len(), 1);
    assert_eq!(document.paragraphs[0].spans[0].range, text_range(1, 3));
    assert_eq!(document.paragraphs[1].spans.len(), 1);
    assert_eq!(document.paragraphs[1].spans[0].range, text_range(0, 2));
    assert_eq!(
        document.paragraphs[0].spans[0].order,
        document.paragraphs[1].spans[0].order
    );
    assert_eq!(
        document.scope_state(text_range(1, 6), ScopeKey::AutoSpaceSuppressed),
        StyleState::Active
    );

    let removed = document.remove_scope_range(text_range(2, 5), ScopeKey::AutoSpaceSuppressed);
    assert_eq!(removed, vec![0, 1]);
    assert_eq!(document.paragraphs[0].spans[0].range, text_range(1, 2));
    assert_eq!(document.paragraphs[1].spans[0].range, text_range(1, 2));
    assert_eq!(
        document.scope_state(text_range(2, 5), ScopeKey::AutoSpaceSuppressed),
        StyleState::Inactive
    );
    assert_eq!(
        document.scope_state(text_range(0, 8), ScopeKey::AutoSpaceSuppressed),
        StyleState::Mixed
    );

    document.set_scope_range(
        text_range(1, 2),
        InlineScopeKind::Decoration(DecorationKind::Emphasis),
    );
    assert_eq!(
        document.scope_state(
            text_range(1, 2),
            ScopeKey::Decoration(DecorationKind::Emphasis)
        ),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(
            text_range(1, 2),
            ScopeKey::Decoration(DecorationKind::BookTitle)
        ),
        StyleState::Inactive
    );
}

#[test]
fn collapsed_cursor_targets_and_noop_on_unformatted_text() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "hello", &initial);
    assert_eq!(document.text_style_target_range(text_range(2, 2)), None);
    assert_eq!(
        document.scope_target_range(text_range(2, 2), ScopeKey::Underline),
        None
    );
    assert_eq!(
        document.text_style_state(text_range(2, 2), |style| style.italic),
        StyleState::Disabled
    );
    assert_eq!(
        document.scope_state(text_range(2, 2), ScopeKey::Underline),
        StyleState::Disabled
    );
    assert!(
        document
            .update_text_style_range(text_range(2, 2), |style| style.italic = true)
            .is_empty()
    );
    assert!(
        document
            .set_scope_range(text_range(2, 2), InlineScopeKind::AutoSpaceSuppressed)
            .is_empty()
    );
    assert!(
        document.paragraphs[0]
            .style_runs
            .iter()
            .all(|run| run.style == TextStyle::default())
    );
    assert!(document.paragraphs[0].spans.is_empty());

    document.set_scope_range(text_range(1, 4), InlineScopeKind::AutoSpaceSuppressed);
    assert_eq!(
        document.scope_state(text_range(2, 2), ScopeKey::AutoSpaceSuppressed),
        StyleState::Active
    );
    assert_eq!(
        document.text_style_state(text_range(2, 2), |style| style.italic),
        StyleState::Inactive
    );
    document.update_text_style_range(text_range(2, 2), |style| style.italic = true);
    assert_eq!(
        document.text_style_state(text_range(1, 4), |style| style.italic),
        StyleState::Active
    );

    document.remove_scope_range(text_range(2, 2), ScopeKey::AutoSpaceSuppressed);
    assert_eq!(
        document.scope_state(text_range(1, 4), ScopeKey::AutoSpaceSuppressed),
        StyleState::Inactive
    );
    assert_eq!(
        document.text_style_state(text_range(2, 2), |style| style.italic),
        StyleState::Active
    );

    let mut empty = parse_document(&huozi, "", &initial);
    assert_eq!(empty.text_style_target_range(text_range(0, 0)), None);
    assert_eq!(
        empty.scope_state(text_range(0, 0), ScopeKey::InlineCode),
        StyleState::Disabled
    );
    assert!(
        empty
            .set_scope_range(text_range(0, 0), InlineScopeKind::Technical)
            .is_empty()
    );
}

#[test]
fn toolbar_state_matrix_and_value_queries() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let document = parse_document(
        &huozi,
        "[weight=700]ab[/weight]cd[link id=\"l1\" target=\"https://a.example\"]ef[/link][link target=\"https://b.example\"]gh[/link][ruby text=\"yī\"]一[/ruby]",
        &initial,
    );
    assert_eq!(
        document.text_style_state(text_range(0, 4), |style| style.font_weight >= 700),
        StyleState::Mixed
    );
    assert_eq!(
        document.text_style_state(text_range(0, 2), |style| style.font_weight >= 700),
        StyleState::Active
    );
    assert_eq!(
        document.text_style_state(text_range(2, 4), |style| style.font_weight >= 700),
        StyleState::Inactive
    );
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.font_weight),
        StyleValueState::Mixed
    );
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.font_size),
        StyleValueState::Active(32.0)
    );
    assert_eq!(
        document.scope_value_state(text_range(4, 8), ScopeKey::Link, |kind| match kind {
            InlineScopeKind::Link { target, .. } => target.clone(),
            _ => panic!("link key mismatch"),
        }),
        StyleValueState::Mixed
    );
    assert_eq!(
        document.scope_value_state(text_range(4, 6), ScopeKey::Link, |kind| match kind {
            InlineScopeKind::Link { id, target } => (id.clone(), target.clone()),
            _ => panic!("link key mismatch"),
        }),
        StyleValueState::Active((Some("l1".to_string()), "https://a.example".to_string()))
    );
    assert_eq!(
        document.scope_value_state(text_range(8, 9), ScopeKey::Ruby(RubyKind::Pinyin), |kind| {
            match kind {
                InlineScopeKind::Ruby(RubyStyle { text, kind, .. }) => (*kind, text.clone()),
                _ => panic!("ruby key mismatch"),
            }
        }),
        StyleValueState::Active((RubyKind::Pinyin, "yī".to_string()))
    );
    assert_eq!(
        document.scope_state(text_range(8, 9), ScopeKey::Ruby(RubyKind::Bopomofo)),
        StyleState::Inactive
    );

    let mut separator = parse_document(&huozi, "abc[br /]def", &initial);
    assert_eq!(
        separator.text_style_state(text_range(3, 4), |style| style.italic),
        StyleState::Disabled
    );
    assert_eq!(
        separator.scope_state(text_range(3, 4), ScopeKey::Underline),
        StyleState::Disabled
    );
    assert!(
        separator
            .update_text_style_range(text_range(3, 4), |style| style.italic = true)
            .is_empty()
    );
}

#[test]
fn clear_scope_range_removes_all_scopes_and_preserves_objects() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "abcdefgh", &initial);
    document.paragraphs[0]
        .objects
        .push(object(text_range(6, 7), "obj"));
    let original_objects = document.paragraphs[0].objects.clone();

    document.set_scope_range(
        text_range(0, 8),
        InlineScopeKind::Underline(LineStyle::default()),
    );
    document.set_scope_range(
        text_range(1, 7),
        InlineScopeKind::Background(BackgroundStyle::default()),
    );
    document.set_scope_range(
        text_range(2, 6),
        InlineScopeKind::Ruby(RubyStyle {
            text: "zhù".to_string(),
            font_families: vec![],
            locale: None,
            kind: RubyKind::Pinyin,
        }),
    );
    document.set_scope_range(
        text_range(3, 5),
        InlineScopeKind::Link {
            id: None,
            target: "https://example.com".to_string(),
        },
    );
    document.set_scope_range(text_range(4, 7), InlineScopeKind::Technical);
    assert!(document.has_local_formatting(text_range(2, 5)));

    assert_eq!(document.clear_scope_range(text_range(2, 5)), vec![0]);
    assert_laminar(&document.paragraphs[0]);
    assert_eq!(document.paragraphs[0].objects, original_objects);
    assert!(!document.has_local_formatting(text_range(2, 5)));
    for key in [
        ScopeKey::Underline,
        ScopeKey::Background,
        ScopeKey::Ruby(RubyKind::Pinyin),
        ScopeKey::Link,
        ScopeKey::Technical,
    ] {
        assert_eq!(
            document.scope_state(text_range(2, 5), key),
            StyleState::Inactive,
            "key {key:?}"
        );
    }
    assert_eq!(
        document.scope_state(text_range(0, 2), ScopeKey::Underline),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(5, 8), ScopeKey::Underline),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(5, 7), ScopeKey::Background),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(5, 6), ScopeKey::Ruby(RubyKind::Pinyin)),
        StyleState::Active
    );
    assert_eq!(
        document.scope_state(text_range(5, 7), ScopeKey::Technical),
        StyleState::Active
    );

    let mut collapsed = parse_document(&huozi, "[underline]abcd[/underline]", &initial);
    assert!(collapsed.has_local_formatting(text_range(2, 2)));
    assert_eq!(collapsed.clear_scope_range(text_range(2, 2)), vec![0]);
    assert!(collapsed.paragraphs[0].spans.is_empty());
    assert!(!collapsed.has_local_formatting(text_range(2, 2)));
    assert_eq!(collapsed.text_style_target_range(text_range(2, 2)), None);
}

#[test]
fn has_local_formatting_tracks_text_overrides_and_scopes() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "abcd", &initial);
    assert!(!document.has_local_formatting(text_range(0, 4)));
    assert!(!document.has_local_formatting(text_range(1, 1)));

    document.update_text_style_range(text_range(1, 3), |style| style.font_weight = 700);
    assert!(document.has_local_formatting(text_range(1, 2)));
    assert!(!document.has_local_formatting(text_range(3, 4)));
    document.clear_text_style_range(text_range(1, 3));
    assert!(!document.has_local_formatting(text_range(0, 4)));

    document.set_scope_range(text_range(0, 2), InlineScopeKind::Technical);
    assert!(document.has_local_formatting(text_range(1, 2)));
    assert!(!document.has_local_formatting(text_range(2, 4)));
}

#[test]
fn text_style_commands_keep_objects_and_unrelated_span_data() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(
        &huozi,
        "ab[object id=\"o\" alt=\"图\" width=10 ascent=8 descent=2 /]cd",
        &initial,
    );
    let original_objects = document.paragraphs[0].objects.clone();
    let ruby = InlineScopeKind::Ruby(RubyStyle {
        text: "zhù".to_string(),
        font_families: vec![],
        locale: None,
        kind: RubyKind::Pinyin,
    });
    document.set_scope_range(text_range(0, 2), ruby);
    let original_spans = document.paragraphs[0].spans.clone();
    document.update_text_style_range(text_range(0, 4), |style| {
        style.fill_color = Color::from_rgba8(220, 38, 38, 255)
    });
    assert_eq!(document.paragraphs[0].objects, original_objects);
    assert_eq!(document.paragraphs[0].spans, original_spans);
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.fill_color),
        StyleValueState::Active(Color::from_rgba8(220, 38, 38, 255))
    );
    assert_eq!(document.paragraphs[0].scalar_len().value(), 5);
    assert_eq!(ScalarOffset::new(5), document.paragraphs[0].scalar_len());
    assert!(matches!(
        document.paragraphs[0].spans[0].kind,
        InlineScopeKind::Ruby(_)
    ));
}

#[test]
fn scope_boundaries_keep_objects_atomic_and_nested_annotations_intact() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(
        &huozi,
        "甲[object alt=插图 width=10 ascent=8 descent=2 /]乙",
        &initial,
    );
    document.set_scope_range(text_range(0, 2), InlineScopeKind::Technical);
    let reparsed = parse_document(&huozi, &document.to_markup(), &initial);
    assert_eq!(reparsed.paragraphs[0].text, "甲插图乙");
    assert_eq!(
        reparsed.paragraphs[0].objects,
        document.paragraphs[0].objects
    );
    assert_eq!(document.paragraphs[0].spans[0].range, text_range(0, 3));
    document.clear_scope_range(text_range(2, 3));
    assert_eq!(document.paragraphs[0].spans[0].range, text_range(0, 1));
    let before = document.clone();
    assert!(
        document
            .set_scope_range(
                text_range(0, 4),
                InlineScopeKind::Ruby(RubyStyle {
                    text: "zhù".to_string(),
                    font_families: vec![],
                    locale: None,
                    kind: RubyKind::Pinyin,
                })
            )
            .is_empty()
    );
    assert_eq!(document, before);

    let mut document = parse_document(&huozi, "[ruby text=abc]甲乙丙[/ruby]", &initial);
    document.set_scope_range(text_range(0, 2), InlineScopeKind::Technical);
    assert_eq!(document.paragraphs[0].spans.len(), 2);
    assert_eq!(document.paragraphs[0].spans[0].range, text_range(0, 3));
    assert_laminar(&document.paragraphs[0]);
}

#[test]
fn removing_outer_scope_preserves_nested_coverage_at_both_edges() {
    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut doc = parse_document(
        &huozi,
        "[underline]a[link target=x]bcde[/link]f[/underline]",
        &initial,
    );
    doc.remove_scope_range(text_range(2, 4), ScopeKey::Underline);
    assert_laminar(&doc.paragraphs[0]);
    let reparsed = parse_document(&huozi, &doc.to_markup(), &initial);
    assert_eq!(
        reparsed.scope_state(text_range(1, 5), ScopeKey::Link),
        StyleState::Active
    );
    assert_eq!(
        reparsed.scope_state(text_range(2, 4), ScopeKey::Underline),
        StyleState::Inactive
    );
    for range in [text_range(0, 2), text_range(4, 6)] {
        assert_eq!(
            reparsed.scope_state(range, ScopeKey::Underline),
            StyleState::Active
        );
    }
}

#[test]
fn scope_commands_preserve_coverage_for_all_small_nested_ranges() {
    use huozi::editing::RichSpan;
    let len = 5;
    for a in 0..len {
        for b in a + 1..=len {
            for c in 0..len {
                for d in c + 1..=len {
                    if !(b <= c || d <= a || (a <= c && d <= b) || (c <= a && b <= d)) {
                        continue;
                    }
                    for start in 0..len {
                        for end in start + 1..=len {
                            let mut base = RichDocument::new(TextStyle::default());
                            base.paragraphs[0].text = "abcde".to_string();
                            base.paragraphs[0].spans = vec![
                                RichSpan {
                                    range: text_range(a, b),
                                    kind: InlineScopeKind::Technical,
                                    order: 0,
                                },
                                RichSpan {
                                    range: text_range(c, d),
                                    kind: InlineScopeKind::AutoSpaceSuppressed,
                                    order: 1,
                                },
                            ];
                            base.paragraphs[0]
                                .spans
                                .sort_by_key(|span| (span.range.start(), span.order));
                            for add in [false, true] {
                                let mut doc = base.clone();
                                if add {
                                    doc.set_scope_range(
                                        text_range(start, end),
                                        InlineScopeKind::Technical,
                                    );
                                } else {
                                    doc.remove_scope_range(
                                        text_range(start, end),
                                        ScopeKey::Technical,
                                    );
                                }
                                assert_laminar(&doc.paragraphs[0]);
                                for pos in 0..len {
                                    let selected = start <= pos && pos < end;
                                    let expected = if selected { add } else { a <= pos && pos < b };
                                    for (key, active) in [
                                        (ScopeKey::Technical, expected),
                                        (ScopeKey::AutoSpaceSuppressed, c <= pos && pos < d),
                                    ] {
                                        assert_eq!(
                                            doc.scope_state(text_range(pos, pos + 1), key)
                                                .is_active(),
                                            active
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn remaining_text_style_fields_set_query_and_clear() {
    use huozi::parser::{FontSynthesis, InlineAttachment};

    let huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
    let initial = TextStyle::default();
    let mut document = parse_document(&huozi, "abcd", &initial);
    document.update_text_style_range(text_range(0, 4), |style| {
        style.locale = "ja-JP".to_string();
        style.font_synthesis = FontSynthesis::Style;
        style.baseline_shift = 2.5;
        style.inline_attachment = InlineAttachment::Previous;
    });
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.locale.clone()),
        StyleValueState::Active("ja-JP".to_string())
    );
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.font_synthesis),
        StyleValueState::Active(FontSynthesis::Style)
    );
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.baseline_shift),
        StyleValueState::Active(2.5)
    );
    assert_eq!(
        document.text_style_value_state(text_range(0, 4), |style| style.inline_attachment),
        StyleValueState::Active(InlineAttachment::Previous)
    );

    for field in [
        TextStyleField::Locale,
        TextStyleField::FontSynthesis,
        TextStyleField::BaselineShift,
        TextStyleField::InlineAttachment,
    ] {
        assert_eq!(
            document.clear_text_style_field_range(text_range(0, 4), field),
            vec![0]
        );
        assert!(
            document
                .clear_text_style_field_range(text_range(0, 4), field)
                .is_empty()
        );
    }
    assert!(document.paragraphs[0].style_runs.is_empty());
}
