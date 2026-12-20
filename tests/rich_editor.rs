#![cfg(feature = "editing")]

use huozi::{
    FontSource, Huozi,
    editing::{RichDocument, RichParagraph, RichStyleRun, RichTextEditor},
    layout::{FirstLineIndent, LayoutStyle, LineLengthGrid},
    parser::{ParagraphStyleOverride, Segment, TextStyle},
};
use tiqian::core::geometry::{scalar_offset, text_range};
use tiqian::core::text_model::RichTextLayerKind;

const TEST_FONT: &[u8] = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");

fn engine() -> Huozi {
    Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap()
}

fn no_grid_layout() -> LayoutStyle {
    LayoutStyle {
        line_length_grid: LineLengthGrid::with_enabled(false),
        ..LayoutStyle::default()
    }
}

fn editor_from_parsed(huozi: &Huozi, sample: &str) -> RichTextEditor {
    let initial_style = TextStyle::default();
    let parsed = huozi
        .parse_text(&vec![Segment::dummy(sample)], &initial_style, None)
        .unwrap();
    let document = RichDocument::from_parsed_text(&parsed, &initial_style);
    RichTextEditor::from_document(document)
}

fn has_underline_layer(result: &tiqian::core::layout_model::LayoutResult) -> bool {
    result.input.rich_text.iter().any(|span| {
        span.layers
            .iter()
            .any(|layer| matches!(layer.kind, RichTextLayerKind::Underline { .. }))
    })
}

fn font_weight_at(paragraph: &RichParagraph, offset: i32) -> i32 {
    let offset = scalar_offset(offset);
    paragraph
        .style_runs
        .iter()
        .find(|run| run.range.start() <= offset && offset < run.range.end())
        .map_or(400, |run| run.style.font_weight)
}

#[test]
fn rich_editor_typing_preserves_styles_and_link_range() {
    let mut huozi = engine();
    let sample = "[weight=700]甲乙[/weight][underline color=\"#1677FF\"]丙[/underline][link id=\"l1\" target=\"https://example.com\"]丁[/link]";
    let mut editor = editor_from_parsed(&huozi, sample);
    editor.set_layout_style(no_grid_layout());
    huozi_refresh(&mut editor, &mut huozi);

    editor.select_range(&mut huozi, text_range(1, 1));
    editor.insert_or_replace_selection(&mut huozi, "新");
    assert_eq!(editor.paragraph().text, "甲新乙丙丁");
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());
    assert_eq!(700, font_weight_at(editor.paragraph(), 0));
    assert_eq!(700, font_weight_at(editor.paragraph(), 1));
    assert_eq!(700, font_weight_at(editor.paragraph(), 2));
    let link = editor
        .paragraph()
        .spans
        .iter()
        .find(|span| matches!(span.kind, huozi::parser::InlineScopeKind::Link { .. }))
        .expect("link span");
    assert_eq!(link.range, text_range(4, 5));
    let underline = editor
        .paragraph()
        .spans
        .iter()
        .find(|span| matches!(span.kind, huozi::parser::InlineScopeKind::Underline(_)))
        .expect("underline span");
    assert_eq!(underline.range, text_range(3, 4));

    editor.select_range(&mut huozi, text_range(1, 3));
    editor.insert_or_replace_selection(&mut huozi, "Z");
    assert_eq!(editor.paragraph().text, "甲Z丙丁");
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());
    assert_eq!(700, font_weight_at(editor.paragraph(), 1));
    {
        let view = editor.layout(&mut huozi);
        assert_eq!("甲Z丙丁", view.result().input.content.text.as_str());
        assert!(view.paragraph_width() > 0.0);
        assert!(view.paragraph_height() > 0.0);
        assert_eq!(None, view.selected_text_for_copy());
    }
}

fn huozi_refresh(editor: &mut RichTextEditor, huozi: &mut Huozi) {
    let _ = editor.layout(huozi);
}

#[test]
fn rich_editor_empty_paragraph_geometry_and_pointer_gestures() {
    let mut huozi = engine();
    let initial_style = TextStyle::default();
    let mut empty = RichTextEditor::new(initial_style.clone());
    empty.set_layout_style(LayoutStyle {
        box_width: Some(200.0),
        line_height: 1.25,
        indent: FirstLineIndent::Fixed(1.0),
        line_length_grid: LineLengthGrid::with_enabled(false),
        ..LayoutStyle::default()
    });
    {
        let view = empty.layout(&mut huozi);
        assert!(view.result().lines.is_empty());
        let caret = view
            .cursor_geometry(2.0)
            .expect("empty rich paragraph cursor");
        assert_eq!(32.0, caret.left);
        assert_eq!(40.0, caret.bottom);
        let area = view.ime_cursor_area();
        assert_eq!(caret.top, area.top);
        assert_eq!(caret.bottom, area.bottom);
        assert!(area.right > area.left);
    }

    let mut paragraph = RichParagraph {
        text: "abcd efgh\n第二行".to_string(),
        ..RichParagraph::default()
    };
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(0, 9),
        style: initial_style,
    });
    let mut editor = RichTextEditor::from_paragraph(paragraph, TextStyle::default());
    editor.set_layout_style(no_grid_layout());
    huozi_refresh(&mut editor, &mut huozi);

    let (first_left, first_right, word_center_x, line_y) = {
        let view = editor.layout(&mut huozi);
        let line = &view.result().lines[0];
        let clusters = view.interaction_index().clusters_for_line(0);
        assert!(clusters.len() >= 3);
        (
            clusters[0].left,
            clusters[0].right,
            (clusters[2].left + clusters[2].right) * 0.5,
            (line.top + line.bottom) * 0.5,
        )
    };

    editor.move_to_point(&mut huozi, first_left + 1.0, line_y);
    assert_eq!(scalar_offset(0), editor.selection().focus().offset());
    editor.select_word_at_point(&mut huozi, (first_left + first_right) * 0.5, line_y);
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(Some("abcd"), view.selected_text().as_deref());
    }
    editor.select_hard_line_at_point(&mut huozi, word_center_x, line_y);
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(Some("abcd efgh"), view.selected_text().as_deref());
    }
    editor.select_range(&mut huozi, text_range(0, 1));
    editor.shift_click_extension(&mut huozi, word_center_x, line_y);
    assert_eq!(scalar_offset(0), editor.selection().anchor().offset());
    assert!(editor.selection().focus().offset() > scalar_offset(1));

    editor.move_to_point(&mut huozi, first_left + 1.0, line_y);
    editor.extend_selection_to_point(&mut huozi, word_center_x, line_y);
    assert!(!editor.selection().is_collapsed());
    {
        let view = editor.layout(&mut huozi);
        let boxes = view.selection_geometry();
        assert!(!boxes.is_empty());
        let mut collected = Vec::new();
        view.selection_geometry_with(|rect| collected.push(rect));
        assert_eq!(boxes, collected);
        assert!(view.cursor_geometry(2.0).is_some());
    }

    editor.move_to_text_start(&mut huozi);
    editor.move_to_line_end(&mut huozi);
    assert_eq!(scalar_offset(9), editor.selection().focus().offset());
    editor.move_to_line_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.selection().focus().offset());
    editor.move_to_hard_line_end(&mut huozi);
    assert_eq!(scalar_offset(9), editor.selection().focus().offset());
    editor.move_to_hard_line_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.selection().focus().offset());
    editor.move_to_text_end(&mut huozi);
    let text_len = editor.paragraph().scalar_len();
    assert_eq!(text_len, editor.selection().focus().offset());
    editor.move_to_text_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.selection().focus().offset());
    editor.select_to_text_end(&mut huozi);
    assert_eq!(
        text_range(0, text_len.value()),
        editor.selection().text_range()
    );
    editor.select_left(&mut huozi);
    assert_eq!(
        text_range(0, text_len.value() - 1),
        editor.selection().text_range()
    );
    editor.move_left(&mut huozi);
    assert!(editor.selection().is_collapsed());
    editor.collapse_selection();
}

#[test]
fn rich_editor_selection_geometry_covers_explicit_newline() {
    let mut huozi = engine();
    let paragraph = RichParagraph {
        text: "a\nb".to_string(),
        ..RichParagraph::default()
    };
    let mut editor = RichTextEditor::from_paragraph(paragraph, TextStyle::default());
    editor.set_layout_style(no_grid_layout());
    editor.select_range(&mut huozi, text_range(1, 2));
    let view = editor.layout(&mut huozi);
    let boxes = view.selection_geometry();
    assert_eq!(1, boxes.len());
    assert!(boxes[0].right > boxes[0].left);
}

#[test]
fn rich_editor_deletes_graphemes_words_and_inline_objects() {
    let mut huozi = engine();
    let mut editor = RichTextEditor::from_paragraph(
        RichParagraph {
            text: "e\u{0301}😀👩‍💻".to_string(),
            ..RichParagraph::default()
        },
        TextStyle::default(),
    );
    editor.set_layout_style(no_grid_layout());
    let length = editor.paragraph().scalar_len();
    editor.move_to_offset(&mut huozi, length);
    editor.backdelete(&mut huozi);
    assert_eq!("e\u{0301}😀", editor.paragraph().text);
    editor.backdelete(&mut huozi);
    assert_eq!("e\u{0301}", editor.paragraph().text);
    editor.backdelete(&mut huozi);
    assert_eq!("", editor.paragraph().text);

    let mut words = RichTextEditor::from_paragraph(
        RichParagraph {
            text: "foo   bar".to_string(),
            ..RichParagraph::default()
        },
        TextStyle::default(),
    );
    words.set_layout_style(no_grid_layout());
    words.move_to_offset(&mut huozi, scalar_offset(0));
    words.delete_word(&mut huozi);
    assert_eq!("   bar", words.paragraph().text);
    words.move_to_offset(&mut huozi, scalar_offset(6));
    words.backdelete_word(&mut huozi);
    assert_eq!("   ", words.paragraph().text);
    assert_eq!(scalar_offset(3), words.selection().focus().offset());
    words.backdelete_word(&mut huozi);
    assert_eq!("", words.paragraph().text);

    let mut object_editor = editor_from_parsed(
        &huozi,
        "甲[object id=\"icon\" alt=\"图标\" width=16 ascent=12 descent=4 /]乙",
    );
    object_editor.set_layout_style(no_grid_layout());
    object_editor.move_to_text_end(&mut huozi);
    object_editor.backdelete(&mut huozi);
    assert_eq!("甲图标", object_editor.paragraph().text);
    object_editor.backdelete(&mut huozi);
    assert_eq!("甲", object_editor.paragraph().text);
    assert!(object_editor.paragraph().objects.is_empty());
}

#[test]
fn rich_editor_copy_projection_includes_ruby_and_object_alt_text() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(
        &huozi,
        "[ruby text=\"tí\"]提[/ruby][object alt=\"图标\" width=16 ascent=12 descent=4 /]椠",
    );
    editor.set_layout_style(no_grid_layout());
    editor.select_all(&mut huozi);
    let view = editor.layout(&mut huozi);
    assert_eq!(Some("提图标椠"), view.selected_text().as_deref());
    assert_eq!(
        "提（tí）图标椠",
        view.selected_text_for_copy().unwrap().as_str()
    );
    assert_eq!("提图标椠", view.text());
}

#[test]
fn rich_editor_width_and_style_changes_refresh_layout_and_generation() {
    let mut huozi = engine();
    let mut editor = RichTextEditor::from_paragraph(
        RichParagraph {
            text: "甲乙丙丁戊己庚辛".to_string(),
            ..RichParagraph::default()
        },
        TextStyle::default(),
    );
    editor.set_layout_style(LayoutStyle {
        box_width: Some(80.0),
        ..no_grid_layout()
    });
    let before = editor.generation();
    {
        let view = editor.layout(&mut huozi);
        assert!(view.result().lines.len() > 1);
        assert_eq!(
            Some(80.0),
            view.result().input.constraints.max_width().into()
        );
        assert!(view.paragraph_width() > 0.0);
    }
    editor.set_layout_style(LayoutStyle {
        box_width: Some(500.0),
        ..no_grid_layout()
    });
    assert_ne!(before, editor.generation());
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(1, view.result().lines.len());
        assert!(view.paragraph_height() > 0.0);
    }
    let before = editor.generation();
    editor.set_paragraph_style(ParagraphStyleOverride {
        indent: Some(FirstLineIndent::Fixed(2.0)),
        ..ParagraphStyleOverride::default()
    });
    assert_ne!(before, editor.generation());
    let view = editor.layout(&mut huozi);
    assert!(view.result().lines[0].indent > 0.0);
}

#[test]
fn rich_editor_ime_overlay_projects_underline_and_respects_cancel_and_commit() {
    let mut huozi = engine();
    let bold = TextStyle {
        font_weight: 700,
        ..TextStyle::default()
    };
    let mut paragraph = RichParagraph {
        text: "abcd".to_string(),
        ..RichParagraph::default()
    };
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(0, 2),
        style: bold,
    });
    let mut editor = RichTextEditor::from_paragraph(paragraph, TextStyle::default());
    editor.set_layout_style(LayoutStyle {
        box_width: Some(400.0),
        ..no_grid_layout()
    });
    editor.select_range(&mut huozi, text_range(1, 2));

    editor.set_compose(&mut huozi, "你好", Some((3, 3)));
    assert!(editor.is_composing());
    assert_eq!(Some(text_range(1, 3)), editor.compose_range());
    assert_eq!("abcd", editor.paragraph().text);
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());
    {
        let view = editor.layout(&mut huozi);
        assert_eq!("a你好cd", view.result().input.content.text.as_str());
        assert_eq!(Some(text_range(1, 3)), view.compose_range());
        assert!(view.cursor_geometry(1.0).is_some());
        assert!(
            view.result()
                .input
                .content
                .source_boundaries
                .contains(&scalar_offset(1))
        );
        assert!(
            view.result()
                .input
                .content
                .source_boundaries
                .contains(&scalar_offset(3))
        );
        assert!(view.result().input.rich_text.iter().any(|span| {
            span.range == text_range(1, 3)
                && span
                    .layers
                    .iter()
                    .any(|layer| matches!(layer.kind, RichTextLayerKind::Underline { .. }))
        }));
        assert_eq!(None, view.selected_text_for_copy());
        assert!(view.ime_cursor_area().right > view.ime_cursor_area().left);
    }

    editor.insert_or_replace_selection(&mut huozi, "X");
    editor.move_left(&mut huozi);
    editor.move_to_point(&mut huozi, 0.0, 0.0);
    editor.select_all(&mut huozi);
    assert_eq!("abcd", editor.paragraph().text);
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());

    editor.set_compose(&mut huozi, "你好", None);
    {
        let view = editor.layout(&mut huozi);
        assert!(view.cursor_geometry(1.0).is_none());
        let area = view.ime_cursor_area();
        assert!(area.right > area.left);
        assert!(view.paragraph_height() > 0.0);
    }

    editor.clear_compose(&mut huozi);
    assert!(!editor.is_composing());
    assert_eq!("abcd", editor.paragraph().text);
    assert_eq!(text_range(1, 2), editor.selection().text_range());
    {
        let view = editor.layout(&mut huozi);
        assert!(!has_underline_layer(view.result()));
        assert!(view.cursor_geometry(1.0).is_some());
    }

    editor.set_compose(&mut huozi, "你好", Some((3, 3)));
    editor.finish_compose(&mut huozi);
    assert!(!editor.is_composing());
    assert_eq!("a你好cd", editor.paragraph().text);
    assert_eq!(scalar_offset(3), editor.selection().focus().offset());
    assert_eq!(700, font_weight_at(editor.paragraph(), 1));
    let view = editor.layout(&mut huozi);
    assert!(!has_underline_layer(view.result()));
    assert!(view.selected_text_for_copy().is_none());
}
