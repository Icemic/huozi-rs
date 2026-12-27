#![cfg(feature = "editing")]

use huozi::{
    FontSource, Huozi,
    editing::{
        Affinity, DocumentSelectionGranularity, RichDocument, RichParagraph, RichTextEditor,
    },
    layout::{ColorSpace, FirstLineIndent, LayoutStyle, LineLengthGrid, RichTextLayoutOutput},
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
fn rich_editor_preserves_br_markers_but_excludes_them_from_projected_input() {
    let mut huozi = engine();
    let mut editor =
        editor_from_parsed(&huozi, "甲[br inlineEllipsis=More blockEllipsis=… /]乙\n丙");
    editor.set_layout_style(LayoutStyle {
        max_lines: Some(0),
        inline_ellipsis: Some(huozi::layout::Ellipsis::new("…")),
        block_ellipsis: Some(huozi::layout::Ellipsis::new("More")),
        ..no_grid_layout()
    });
    let view = editor.layout(&mut huozi);
    assert_eq!(2, view.paragraph_result(1).unwrap().lines.len());
    for i in 0..2 {
        let result = view.paragraph_result(i).unwrap();
        assert_eq!(i32::MAX, result.input.constraints.max_lines());
        assert!(result.input.paragraph_style.inline_ellipsis.is_none());
        assert!(result.input.paragraph_style.block_ellipsis.is_none());
    }
    assert!(
        editor
            .document()
            .to_markup()
            .contains("inlineEllipsis=More")
    );
}

#[test]
fn static_ellipsis_survives_rich_ime_edit_but_only_affects_static_output() {
    let mut huozi = engine();
    let mut snapshot = |enabled: bool| {
        let sample = if enabled {
            "甲乙丙丁[br inlineEllipsis=末 blockEllipsis=更多 blockEllipsisOffset=16 /]第二段[br /]尾"
        } else {
            "甲乙丙丁[br /]第二段[br /]尾"
        };
        let mut editor = editor_from_parsed(&huozi, sample);
        editor.set_layout_style(LayoutStyle {
            box_width: Some(64.0),
            box_height: Some(100.0),
            text_wrap: huozi::layout::TextWrapMode::NoWrap,
            max_lines: enabled.then_some(1),
            inline_ellipsis: enabled.then(|| huozi::layout::Ellipsis::new("…")),
            block_ellipsis: enabled.then(|| huozi::layout::Ellipsis::new("…")),
            ..no_grid_layout()
        });
        editor.select_all(&mut huozi);
        let view = editor.layout(&mut huozi);
        for i in 0..3 {
            let paragraph = view.paragraph_result(i).unwrap();
            assert!(paragraph.lines.iter().all(|line| line.ellipsis.is_none()));
        }
        assert_eq!(
            "甲乙丙丁\n第二段\n尾",
            view.selected_text_for_copy().unwrap().as_str()
        );
        let selection = view.selection_geometry();
        assert!(selection.iter().any(|r| r.bottom > 100.0));
        let output = view.render(&mut huozi, ColorSpace::SRGB);
        assert!(!output.truncated && output.ellipses.is_empty());
        assert_eq!((96, 7), (output.height, output.glyphs.len()));
        editor.move_to_text_end(&mut huozi);
        editor.set_compose(&mut huozi, "你好", Some((3, 3)));
        let view = editor.layout(&mut huozi);
        let caret = view.cursor_geometry(1.0).unwrap();
        let ime = view.ime_cursor_area();
        assert!(caret.bottom > 100.0);
        let composed = view.render(&mut huozi, ColorSpace::SRGB);
        assert!(!composed.truncated && composed.ellipses.is_empty());
        assert_outputs_equal(&output, &composed, "视口外的输入法预编辑");
        editor.finish_compose(&mut huozi);
        (
            output,
            (selection, caret, ime),
            editor.document().to_markup(),
        )
    };
    let (off, before, _) = snapshot(false);
    let (on, after, markup) = snapshot(true);
    assert_eq!(before, after);
    assert_outputs_equal(&off, &on, "富文本省略开关");
    assert!(markup.ends_with("尾你好"), "{markup}");
    assert!(markup.contains("inlineEllipsis=末"));
    let segments = vec![Segment::dummy(&markup)];
    // 末段从上一段继承行内标记，提交预编辑文字后才会超宽。
    let inline = huozi
        .layout_parse(
            &segments,
            &LayoutStyle {
                box_width: Some(64.0),
                text_wrap: huozi::layout::TextWrapMode::NoWrap,
                ..no_grid_layout()
            },
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert!(inline.truncated);
    assert_eq!(2, inline.ellipses.len());
    for (row, marker) in [1, 2].into_iter().zip(&inline.ellipses) {
        assert_eq!(huozi::layout::EllipsisDirection::Inline, marker.direction);
        assert_eq!((row, 32.0), (marker.row, marker.rect.width()));
    }
    let output = huozi
        .layout_parse(
            &segments,
            &LayoutStyle {
                box_width: Some(192.0),
                max_lines: Some(2),
                ..no_grid_layout()
            },
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert!(output.truncated);
    assert_eq!(1, output.ellipses.len());
    let marker = output.ellipses[0];
    assert_eq!(huozi::layout::EllipsisDirection::Block, marker.direction);
    assert_eq!(
        (1, 64.0, 16.0),
        (marker.row, marker.rect.width(), marker.offset)
    );
}

#[test]
fn multi_paragraph_navigation_and_cross_selection() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "abc def[br /]ghi jkl");
    editor.set_layout_style(LayoutStyle {
        box_width: Some(500.0),
        ..no_grid_layout()
    });
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(2, view.paragraph_count());
        let p0_height = view.paragraph_height_at(0).unwrap();
        let p1_y = view.paragraph_y_offset(1).unwrap();
        assert!(p1_y >= p0_height - 0.01);
        assert_eq!(Some(0), view.paragraph_row_offset(0));
        assert_eq!(Some(1), view.paragraph_row_offset(1));
    }

    editor.move_to_offset(&mut huozi, scalar_offset(7));
    assert_eq!(0, editor.active_paragraph_index());
    assert_eq!(scalar_offset(7), editor.selection().focus().offset());

    editor.move_right(&mut huozi);
    assert_eq!(1, editor.active_paragraph_index());
    assert_eq!(scalar_offset(8), editor.selection().focus().offset());
    editor.move_left(&mut huozi);
    assert_eq!(scalar_offset(7), editor.selection().focus().offset());

    editor.move_to_offset(&mut huozi, scalar_offset(0));
    editor.move_word_right(&mut huozi);
    assert_eq!(scalar_offset(3), editor.selection().focus().offset());
    editor.move_word_right(&mut huozi);
    assert_eq!(scalar_offset(7), editor.selection().focus().offset());
    editor.move_word_right(&mut huozi);
    assert_eq!(scalar_offset(8), editor.selection().focus().offset());
    editor.move_word_left(&mut huozi);
    assert_eq!(scalar_offset(7), editor.selection().focus().offset());

    editor.move_to_offset(&mut huozi, scalar_offset(9));
    editor.move_up(&mut huozi);
    assert_eq!(0, editor.active_paragraph_index());
    assert!(editor.selection().focus().offset() <= scalar_offset(7));
    editor.move_down(&mut huozi);
    assert_eq!(1, editor.active_paragraph_index());

    editor.move_to_offset(&mut huozi, scalar_offset(9));
    editor.move_to_text_end(&mut huozi);
    assert_eq!(scalar_offset(15), editor.selection().focus().offset());
    editor.move_to_text_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.selection().focus().offset());

    editor.select_range(&mut huozi, text_range(4, 11));
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(Some("def\nghi".to_string()), view.selected_text());
        assert_eq!("def\nghi", view.selected_text_for_copy().unwrap().as_str());
        let boxes = view.selection_geometry();
        assert!(boxes.len() >= 2);
        assert!(boxes[0].bottom <= boxes[boxes.len() - 1].top + 0.01);
        assert!(boxes.iter().any(|rect| rect.top > boxes[0].top + 0.01));
    }

    editor.select_range(&mut huozi, text_range(1, 13));
    assert_eq!(scalar_offset(13), editor.selection().focus().offset());
}

#[test]
fn multi_paragraph_pointer_selection_and_cursor_state() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "abc def[br /]ghi jkl");
    editor.set_layout_style(LayoutStyle {
        box_width: Some(500.0),
        ..no_grid_layout()
    });
    let (p0_y, p1_y, p0_center_x, p1_center_x) = {
        let view = editor.layout(&mut huozi);
        let p0_line = &view.paragraph_result(0).unwrap().lines[0];
        let p1_line = &view.paragraph_result(1).unwrap().lines[0];
        let p1_offset = view.paragraph_y_offset(1).unwrap();
        let p0_clusters = view
            .paragraph_interaction_index(0)
            .unwrap()
            .clusters_for_line(0);
        let p1_clusters = view
            .paragraph_interaction_index(1)
            .unwrap()
            .clusters_for_line(0);
        (
            (p0_line.top + p0_line.bottom) * 0.5,
            p1_offset + (p1_line.top + p1_line.bottom) * 0.5,
            (p0_clusters[2].left + p0_clusters[2].right) * 0.5,
            (p1_clusters[2].left + p1_clusters[2].right) * 0.5,
        )
    };

    editor.move_to_point(&mut huozi, p1_center_x, p1_y);
    assert_eq!(1, editor.active_paragraph_index());
    assert!(editor.selection().focus().offset() >= scalar_offset(8));
    editor.select_word_at_point(&mut huozi, p1_center_x, p1_y);
    assert_eq!(
        DocumentSelectionGranularity::Word,
        editor.selection().granularity()
    );
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(Some("jkl".to_string()), view.selected_text());
    }
    editor.select_hard_line_at_point(&mut huozi, p1_center_x, p1_y);
    assert_eq!(
        DocumentSelectionGranularity::Line,
        editor.selection().granularity()
    );
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(Some("ghi jkl".to_string()), view.selected_text());
    }

    editor.move_to_point(&mut huozi, p0_center_x, p0_y);
    editor.extend_selection_to_point(&mut huozi, p1_center_x, p1_y);
    {
        let view = editor.layout(&mut huozi);
        assert!(view.selected_text().unwrap().contains('\n'));
    }
    editor.select_range(&mut huozi, text_range(0, 1));
    editor.shift_click_extension(&mut huozi, p1_center_x, p1_y);
    assert_eq!(scalar_offset(0), editor.selection().anchor().offset());
    assert!(editor.selection().focus().offset() > scalar_offset(8));

    editor.move_to_offset(&mut huozi, scalar_offset(9));
    editor.move_up(&mut huozi);
    assert!(editor.selection().h_pos().is_some());
    editor.move_right(&mut huozi);
    assert!(editor.selection().h_pos().is_none());

    editor.move_to_offset(&mut huozi, scalar_offset(7));
    assert_eq!(Affinity::Upstream, editor.selection().focus().affinity());
    editor.move_to_offset(&mut huozi, scalar_offset(8));
    assert_eq!(Affinity::Downstream, editor.selection().focus().affinity());
}

#[test]
fn editing_earlier_paragraph_updates_later_offsets() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "abcd[br /]ef");
    editor.set_layout_style(LayoutStyle {
        box_width: Some(40.0),
        ..no_grid_layout()
    });
    let (y_before, row_before) = {
        let view = editor.layout(&mut huozi);
        (
            view.paragraph_y_offset(1).unwrap(),
            view.paragraph_row_offset(1).unwrap(),
        )
    };
    editor.move_to_offset(&mut huozi, scalar_offset(0));
    editor.insert_or_replace_selection(&mut huozi, "一二三四");
    let (y_after, row_after) = {
        let view = editor.layout(&mut huozi);
        (
            view.paragraph_y_offset(1).unwrap(),
            view.paragraph_row_offset(1).unwrap(),
        )
    };
    assert!(y_after > y_before);
    assert!(row_after > row_before);
}

#[test]
fn cross_paragraph_delete_merges_and_keeps_first_paragraph_style() {
    let mut huozi = engine();
    let document = RichDocument {
        initial_text_style: TextStyle::default(),
        paragraphs: vec![
            RichParagraph {
                text: "abc".to_string(),
                paragraph_style: ParagraphStyleOverride {
                    indent: Some(FirstLineIndent::Fixed(1.0)),
                    ..Default::default()
                },
                ..RichParagraph::default()
            },
            RichParagraph {
                text: "def".to_string(),
                paragraph_style: ParagraphStyleOverride {
                    indent: Some(FirstLineIndent::Fixed(2.0)),
                    ..Default::default()
                },
                ..RichParagraph::default()
            },
        ],
    };
    let mut editor = RichTextEditor::from_document(document);
    editor.set_layout_style(no_grid_layout());
    editor.select_range(&mut huozi, text_range(1, 5));
    editor.delete_selection(&mut huozi);
    assert_eq!(1, editor.document().paragraphs.len());
    assert_eq!("aef", editor.document().paragraphs[0].text);
    assert_eq!(
        Some(FirstLineIndent::Fixed(1.0)),
        editor.document().paragraphs[0].paragraph_style.indent
    );
    assert_eq!(scalar_offset(1), editor.selection().focus().offset());
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(1, view.paragraph_count());
        assert_eq!("aef", view.result().input.content.text.as_str());
    }
}

#[test]
fn split_and_merge_paragraphs_and_empty_paragraph_geometry() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "[underline]甲乙丙[/underline]");
    editor.set_layout_style(no_grid_layout());
    editor.set_paragraph_style(ParagraphStyleOverride {
        indent: Some(FirstLineIndent::Fixed(1.0)),
        ..Default::default()
    });
    editor.move_to_offset(&mut huozi, scalar_offset(1));
    editor.insert_paragraph_break(&mut huozi);
    assert_eq!(2, editor.document().paragraphs.len());
    assert_eq!("甲", editor.document().paragraphs[0].text);
    assert_eq!("乙丙", editor.document().paragraphs[1].text);
    assert_eq!(
        Some(FirstLineIndent::Fixed(1.0)),
        editor.document().paragraphs[1].paragraph_style.indent
    );
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());
    assert_eq!(1, editor.document().paragraphs[0].spans.len());
    assert_eq!(1, editor.document().paragraphs[1].spans.len());
    editor.backdelete(&mut huozi);
    assert_eq!(1, editor.document().paragraphs.len());
    assert_eq!("甲乙丙", editor.document().paragraphs[0].text);
    assert_eq!(1, editor.document().paragraphs[0].spans.len());
    assert_eq!(
        text_range(0, 3),
        editor.document().paragraphs[0].spans[0].range
    );
    assert_eq!(scalar_offset(1), editor.selection().focus().offset());

    let mut empty_editor = editor_from_parsed(&huozi, "甲[br /][br /]乙");
    empty_editor.set_layout_style(no_grid_layout());
    {
        let view = empty_editor.layout(&mut huozi);
        assert_eq!(3, view.paragraph_count());
    }
    empty_editor.move_to_offset(&mut huozi, scalar_offset(2));
    assert_eq!(1, empty_editor.active_paragraph_index());
    {
        let view = empty_editor.layout(&mut huozi);
        let caret = view.cursor_geometry(2.0).expect("empty paragraph cursor");
        assert!(caret.bottom > caret.top);
        let p1_y = view.paragraph_y_offset(1).unwrap();
        assert!((caret.top - p1_y).abs() < 0.01);
        let p1_height = view.paragraph_height_at(1).unwrap();
        assert!((caret.bottom - caret.top - p1_height).abs() < 0.01);
    }
    empty_editor.select_range(&mut huozi, text_range(1, 3));
    {
        let view = empty_editor.layout(&mut huozi);
        assert_eq!(Some("\n\n".to_string()), view.selected_text());
        let boxes = view.selection_geometry();
        assert_eq!(2, boxes.len());
        assert!(boxes[0].right > boxes[0].left);
        assert!(boxes[1].right > boxes[1].left);
        assert!(boxes[1].top > boxes[0].top);
    }
}

#[test]
fn render_matches_layout_parse_and_applies_box_height_clipping() {
    let mut huozi = engine();
    let sample = "甲[background color=\"#FFF3BF\" paddingX=2 paddingY=1 radius=3]背[underline color=\"#1677FF\"]下[/underline][/background][ruby text=\"tí\"]提[/ruby][emphasis]重[/emphasis][link id=\"l1\" target=\"https://example.com\"]链[/link][code font=\"monospace\" color=\"#1E1E23\" paddingX=4 padY=2 radius=3]码[/code][object id=\"obj\" alt=\"图\" width=16 ascent=12 descent=4 /]尾[br indent=2 lineHeight=36 blockIndent=1 /]第二段[br /][br /]末段";
    let initial_style = TextStyle::default();
    let parsed = huozi
        .parse_text(&vec![Segment::dummy(sample)], &initial_style, None)
        .unwrap();
    let document = RichDocument::from_parsed_text(&parsed, &initial_style);
    let mut editor = RichTextEditor::from_document(document);
    let layout_style = LayoutStyle {
        box_width: Some(220.0),
        line_height: 1.4,
        indent: FirstLineIndent::Fixed(1.0),
        ..no_grid_layout()
    };
    editor.set_layout_style(layout_style.clone());
    let rendered = {
        let view = editor.layout(&mut huozi);
        view.render(&mut huozi, ColorSpace::SRGB)
    };
    let expected = huozi
        .layout_parse(
            &vec![Segment::dummy(sample)],
            &layout_style,
            &initial_style,
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert_outputs_equal(&expected, &rendered, "full document");

    let clipped_style = LayoutStyle {
        box_height: Some(60.0),
        ..layout_style.clone()
    };
    let mut editor =
        RichTextEditor::from_document(RichDocument::from_parsed_text(&parsed, &initial_style));
    editor.set_layout_style(clipped_style.clone());
    let rendered = {
        let view = editor.layout(&mut huozi);
        view.render(&mut huozi, ColorSpace::SRGB)
    };
    let expected = huozi
        .layout_parse(
            &vec![Segment::dummy(sample)],
            &clipped_style,
            &initial_style,
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    // 静态结果保留相交行，编辑器的视口仍只显示完整行。
    assert!(expected.truncated);
    assert_eq!(96, expected.height);
    assert_eq!(48, rendered.height);
    assert!(!rendered.truncated);
    let first_line = huozi
        .layout_parse(
            &vec![Segment::dummy(sample)],
            &LayoutStyle {
                max_lines: Some(1),
                ..clipped_style
            },
            &initial_style,
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert_outputs_equal(&first_line, &rendered, "clipped document");

    let doc_len = editor
        .document()
        .paragraphs
        .iter()
        .map(|p| p.scalar_len().value())
        .sum::<i32>()
        + editor.document().paragraphs.len() as i32
        - 1;
    editor.move_to_offset(&mut huozi, scalar_offset(doc_len));
    editor.insert_or_replace_selection(&mut huozi, "新");
    assert_eq!("末段新", editor.document().paragraphs.last().unwrap().text);
    {
        let view = editor.layout(&mut huozi);
        assert!(view.cursor_geometry(2.0).is_some());
        assert!(view.result().lines.len() >= 1);
        assert!(view.result().size.height > 0.0);
    }
}

#[test]
fn editor_geometry_does_not_touch_atlas_until_render() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "甲[br /]乙");
    editor.set_layout_style(no_grid_layout());
    let version = huozi.image_version();
    {
        let view = editor.layout(&mut huozi);
        let _ = view.selection_geometry();
        let _ = view.cursor_geometry(2.0);
        let _ = view.ime_cursor_area();
        view.render(&mut huozi, ColorSpace::SRGB);
    }
    assert_ne!(version, huozi.image_version());
    let version = huozi.image_version();
    editor.select_all(&mut huozi);
    editor.move_left(&mut huozi);
    {
        let view = editor.layout(&mut huozi);
        let _ = view.selection_geometry();
        let _ = view.cursor_geometry(2.0);
    }
    assert_eq!(version, huozi.image_version());
}

#[test]
fn single_paragraph_compose_preserves_later_paragraph_offsets() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "abcd[br /]ef");
    editor.set_layout_style(no_grid_layout());
    editor.select_range(&mut huozi, text_range(1, 3));
    editor.set_compose(&mut huozi, "X", Some((1, 1)));
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(2, view.paragraph_count());
        assert_eq!(
            "aXd",
            view.paragraph_result(0)
                .unwrap()
                .input
                .content
                .text
                .as_str()
        );
        assert_eq!(
            "ef",
            view.paragraph_result(1)
                .unwrap()
                .input
                .content
                .text
                .as_str()
        );
        assert!(view.paragraph_y_offset(1).unwrap() > 0.0);
    }
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());
    editor.finish_compose(&mut huozi);
    assert_eq!("aXd", editor.document().paragraphs[0].text);
    assert_eq!("ef", editor.document().paragraphs[1].text);
    assert_eq!(scalar_offset(2), editor.selection().focus().offset());
}

#[test]
fn cross_paragraph_ime_overlay_commit_and_cancel() {
    let mut huozi = engine();
    let mut editor = editor_from_parsed(&huozi, "ab[br /]cd");
    editor.set_layout_style(no_grid_layout());
    editor.select_range(&mut huozi, text_range(1, 4));
    editor.set_compose(&mut huozi, "你好", Some((3, 3)));
    assert!(editor.is_composing());
    assert_eq!("ab", editor.document().paragraphs[0].text);
    assert_eq!("cd", editor.document().paragraphs[1].text);
    {
        let view = editor.layout(&mut huozi);
        assert_eq!("a你好d", view.result().input.content.text.as_str());
        assert_eq!(1, view.paragraph_count());
        assert!(view.result().input.rich_text.iter().any(|span| {
            span.layers
                .iter()
                .any(|layer| matches!(layer.kind, RichTextLayerKind::Underline { .. }))
        }));
    }
    editor.clear_compose(&mut huozi);
    assert!(!editor.is_composing());
    assert_eq!(text_range(1, 4), editor.selection().text_range());
    assert_eq!(2, editor.document().paragraphs.len());

    editor.select_range(&mut huozi, text_range(1, 4));
    editor.set_compose(&mut huozi, "你好", Some((3, 3)));
    editor.finish_compose(&mut huozi);
    assert!(!editor.is_composing());
    assert_eq!(1, editor.document().paragraphs.len());
    assert_eq!("a你好d", editor.document().paragraphs[0].text);
    assert_eq!(scalar_offset(3), editor.selection().focus().offset());
}
