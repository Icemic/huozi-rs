#![cfg(feature = "editing")]

use csscolorparser::Color;
use huozi::{
    FontSource, Huozi,
    editing::PlainEditor,
    glyph_vertices::UnitVertices,
    layout::{
        ColorSpace, FirstLineIndent, LayoutStyle, LineLengthGrid, ParagraphAlignment,
        RichTextLayoutOutput,
    },
    parser::{Segment, ShadowStyle, StrokeStyle, TextStyle},
};
use tiqian::core::geometry::{scalar_offset, text_range};
use tiqian::core::text_model::RichTextLayerKind;

const TEST_FONT: &[u8] = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");

fn engine() -> Huozi {
    Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap()
}

fn plain_editor(text_style: TextStyle, layout_style: LayoutStyle, text: &str) -> PlainEditor {
    let mut editor = PlainEditor::new(text_style);
    editor.set_layout_style(layout_style);
    editor.set_text(text);
    editor
}

fn layout_no_grid() -> LayoutStyle {
    LayoutStyle {
        line_length_grid: LineLengthGrid::with_enabled(false),
        ..LayoutStyle::default()
    }
}

#[test]
fn plain_editor_input_ignores_static_line_and_marker_settings() {
    let mut huozi = engine();
    let mut editor = plain_editor(
        TextStyle::default(),
        LayoutStyle {
            box_width: Some(64.0),
            max_lines: Some(0),
            inline_ellipsis: Some(huozi::layout::Ellipsis::new("…")),
            block_ellipsis: Some(huozi::layout::Ellipsis::new("…")),
            ..layout_no_grid()
        },
        "甲乙\n丙",
    );
    let view = editor.layout(&mut huozi);
    let result = view.result();
    assert_eq!(2, result.lines.len());
    assert_eq!(i32::MAX, result.input.constraints.max_lines());
    assert!(result.input.paragraph_style.inline_ellipsis.is_none());
    assert!(result.input.paragraph_style.block_ellipsis.is_none());
}

#[test]
fn static_ellipsis_does_not_change_plain_editing_or_rendering() {
    let mut huozi = engine();
    let sample = "甲乙丙丁\n末行";
    let mut snapshot = |enabled: bool| {
        let mut editor = plain_editor(
            TextStyle::default(),
            LayoutStyle {
                box_width: Some(64.0),
                box_height: Some(60.0),
                text_wrap: huozi::layout::TextWrapMode::NoWrap,
                max_lines: enabled.then_some(0),
                inline_ellipsis: enabled.then(|| huozi::layout::Ellipsis::new("…")),
                block_ellipsis: enabled.then(|| huozi::layout::Ellipsis::new("末")),
                ..layout_no_grid()
            },
            sample,
        );
        editor.select_all(&mut huozi);
        let view = editor.layout(&mut huozi);
        assert!(
            view.result()
                .lines
                .iter()
                .all(|line| line.ellipsis.is_none())
        );
        assert_eq!(sample, view.selected_text_for_copy().unwrap().as_str());
        let selection = view.selection_geometry();
        assert!(selection.iter().any(|rect| rect.bottom > 60.0));
        let output = view.render(&mut huozi, ColorSpace::SRGB);
        assert!(!output.truncated && output.ellipses.is_empty());
        assert_eq!((48, 4), (output.height, output.glyphs.len()));
        editor.move_to_text_end(&mut huozi);
        editor.set_compose("你好", Some((3, 3)));
        let view = editor.layout(&mut huozi);
        let caret = view.cursor_geometry(1.0).unwrap();
        let ime = view.ime_cursor_area();
        assert!(caret.bottom > 60.0);
        let composed = view.render(&mut huozi, ColorSpace::SRGB);
        assert!(!composed.truncated && composed.ellipses.is_empty());
        assert_outputs_equal(&output, &composed, "视口外的输入法预编辑");
        editor.finish_compose();
        assert_eq!("甲乙丙丁\n末行你好", editor.raw_text());
        (output, (selection, caret, ime))
    };
    let (off, before) = snapshot(false);
    let (on, after) = snapshot(true);
    assert_eq!(before, after);
    assert_outputs_equal(&off, &on, "纯文本省略开关");
}

#[test]
fn plain_editor_empty_input_exposes_caret_geometry_and_ime_area() {
    let mut huozi = engine();
    let mut editor = PlainEditor::new(TextStyle::default());
    editor.set_layout_style(LayoutStyle {
        box_width: Some(200.0),
        line_height: 1.25,
        indent: FirstLineIndent::Fixed(1.0),
        line_length_grid: LineLengthGrid::with_enabled(false),
        ..LayoutStyle::default()
    });

    let view = editor.layout(&mut huozi);
    assert!(view.result().lines.is_empty());
    assert!(view.selection_geometry().is_empty());
    assert_eq!("", view.text().to_string());
    assert_eq!(None, view.selected_text());

    let caret = view.cursor_geometry(2.0).expect("空输入应显示光标");
    assert_eq!(32.0, caret.left);
    assert_eq!(34.0, caret.right);
    assert_eq!(0.0, caret.top);
    assert_eq!(40.0, caret.bottom);

    let area = view.ime_cursor_area();
    assert_eq!(caret.top, area.top);
    assert_eq!(caret.bottom, area.bottom);
    assert!(area.left >= 0.0);
    assert!(area.right <= 200.0);
    assert!(area.right > area.left);
}

#[test]
fn plain_editor_deletes_graphemes_and_words() {
    let mut huozi = engine();
    let mut editor = plain_editor(TextStyle::default(), layout_no_grid(), "e\u{0301}😀👩‍💻");
    let length = editor.raw_text().chars().count() as i32;
    editor.move_to_offset(&mut huozi, scalar_offset(length));
    editor.backdelete();
    assert_eq!("e\u{0301}😀", editor.raw_text());
    editor.backdelete();
    assert_eq!("e\u{0301}", editor.raw_text());
    editor.backdelete();
    assert_eq!("", editor.raw_text());
    editor.backdelete();
    assert_eq!("", editor.raw_text());

    editor.set_text("a\r\nb");
    editor.move_to_offset(&mut huozi, scalar_offset(3));
    editor.backdelete();
    assert_eq!("ab", editor.raw_text());
    assert_eq!(scalar_offset(1), editor.raw_selection().focus().offset());

    editor.set_text("foo   bar");
    editor.move_to_offset(&mut huozi, scalar_offset(0));
    editor.delete_word();
    assert_eq!("   bar", editor.raw_text());
    editor.move_to_offset(&mut huozi, scalar_offset(6));
    editor.backdelete_word();
    assert_eq!("   ", editor.raw_text());
    assert_eq!(scalar_offset(3), editor.raw_selection().focus().offset());
    editor.backdelete_word();
    assert_eq!("", editor.raw_text());
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());
}

#[test]
fn plain_editor_interaction_methods_track_selection_and_avoid_relayout() {
    let mut huozi = engine();
    let mut editor = plain_editor(TextStyle::default(), layout_no_grid(), "abcd");
    editor.move_to_offset(&mut huozi, scalar_offset(0));
    editor.move_right(&mut huozi);
    assert_eq!(scalar_offset(1), editor.raw_selection().focus().offset());
    editor.select_right(&mut huozi);
    assert_eq!(text_range(1, 2), editor.raw_selection().text_range());
    editor.select_all(&mut huozi);
    assert_eq!(text_range(0, 4), editor.raw_selection().text_range());
    editor.move_right(&mut huozi);
    assert!(editor.raw_selection().is_collapsed());
    assert_eq!(scalar_offset(4), editor.raw_selection().focus().offset());
    editor.move_left(&mut huozi);
    assert_eq!(scalar_offset(3), editor.raw_selection().focus().offset());
    editor.move_word_left(&mut huozi);
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());
    editor.select_word_right(&mut huozi);
    assert_eq!(text_range(0, 4), editor.raw_selection().text_range());
    editor.select_left(&mut huozi);
    assert_eq!(scalar_offset(0), editor.raw_selection().anchor().offset());
    editor.collapse_selection();
    assert!(editor.raw_selection().is_collapsed());

    editor.move_to_offset(&mut huozi, scalar_offset(2));
    editor.move_to_line_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());
    editor.move_to_line_end(&mut huozi);
    assert_eq!(scalar_offset(4), editor.raw_selection().focus().offset());
    editor.move_to_hard_line_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());
    editor.move_to_hard_line_end(&mut huozi);
    assert_eq!(scalar_offset(4), editor.raw_selection().focus().offset());
    editor.move_to_text_end(&mut huozi);
    assert_eq!(scalar_offset(4), editor.raw_selection().focus().offset());
    editor.move_to_text_start(&mut huozi);
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());
    editor.select_range(&mut huozi, text_range(1, 1));
    editor.select_to_text_end(&mut huozi);
    assert_eq!(text_range(1, 4), editor.raw_selection().text_range());
    editor.select_to_text_start(&mut huozi);
    assert_eq!(text_range(0, 1), editor.raw_selection().text_range());

    editor.select_range(&mut huozi, text_range(1, 3));
    {
        let view = editor.layout(&mut huozi);
        assert_eq!("bc", view.selected_text_for_copy().unwrap().as_str());
        assert_eq!("bc", view.text_for_copy(text_range(1, 3)).as_str());
    }

    // 连续移动后再次读取视图时布局结果仍复用同一份缓存，不重新排版。
    editor.refresh_layout(&mut huozi);
    let before = {
        let view = editor.layout(&mut huozi);
        view.result() as *const _
    };
    editor.move_left(&mut huozi);
    editor.move_right(&mut huozi);
    let after = {
        let view = editor.layout(&mut huozi);
        view.result() as *const _
    };
    assert_eq!(before, after);

    editor.move_to_offset(&mut huozi, scalar_offset(0));
    let generation = editor.generation();
    editor.move_up(&mut huozi);
    assert_eq!(generation, editor.generation());
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());
}

#[test]
fn plain_editor_pointer_gestures_select_words_lines_and_ranges() {
    let mut huozi = engine();
    let mut editor = plain_editor(TextStyle::default(), layout_no_grid(), "abcd efgh\n第二行");
    editor.refresh_layout(&mut huozi);

    let (first_left, first_right, word_center_x, word_center_y) = {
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

    editor.move_to_point(&mut huozi, first_left + 1.0, word_center_y);
    assert!(editor.raw_selection().is_collapsed());
    assert_eq!(scalar_offset(0), editor.raw_selection().focus().offset());

    editor.select_word_at_point(&mut huozi, (first_left + first_right) * 0.5, word_center_y);
    assert_eq!(Some("abcd"), editor.selected_text());

    editor.select_line_at_point(&mut huozi, word_center_x, word_center_y);
    assert_eq!(Some("abcd efgh"), editor.selected_text());
    editor.select_hard_line_at_point(&mut huozi, word_center_x, word_center_y);
    assert_eq!(Some("abcd efgh"), editor.selected_text());

    editor.select_range(&mut huozi, text_range(0, 1));
    editor.shift_click_extension(&mut huozi, word_center_x, word_center_y);
    assert_eq!(scalar_offset(0), editor.raw_selection().anchor().offset());
    assert!(editor.raw_selection().focus().offset() > scalar_offset(1));

    editor.move_to_point(&mut huozi, first_left + 1.0, word_center_y);
    editor.extend_selection_to_point(&mut huozi, word_center_x, word_center_y);
    assert!(!editor.raw_selection().is_collapsed());
    assert!(editor.raw_selection().text_range().end() > scalar_offset(1));

    {
        let view = editor.layout(&mut huozi);
        assert_eq!(view.selection_geometry(), {
            let mut collected = Vec::new();
            view.selection_geometry_with(|rect| collected.push(rect));
            collected
        });
        assert!(!view.selection_geometry().is_empty());
    }
}

#[test]
fn plain_editor_selection_geometry_covers_explicit_newline() {
    let mut huozi = engine();
    let mut editor = plain_editor(TextStyle::default(), layout_no_grid(), "a\nb");
    editor.select_range(&mut huozi, text_range(1, 2));
    let view = editor.layout(&mut huozi);
    let boxes = view.selection_geometry();
    assert_eq!(1, boxes.len());
    assert!(boxes[0].right > boxes[0].left);
}

#[test]
fn plain_editor_width_change_relayouts_and_updates_generation() {
    let mut huozi = engine();
    let mut editor = plain_editor(TextStyle::default(), layout_no_grid(), "甲乙丙丁戊己庚辛");
    editor.set_width(Some(80.0));
    let before = editor.generation();
    editor.set_width(Some(500.0));
    assert_ne!(before, editor.generation());
    assert_eq!(Some(500.0), editor.width());
    {
        let view = editor.layout(&mut huozi);
        assert_eq!(1, view.result().lines.len());
    }
    editor.set_layout_style(LayoutStyle {
        box_width: Some(80.0),
        ..layout_no_grid()
    });
    assert_eq!(Some(80.0), editor.width());
    let view = editor.layout(&mut huozi);
    assert!(view.result().lines.len() > 1);
}

#[test]
fn plain_editor_ime_compose_tracks_preedit_cursor_and_underline() {
    let mut huozi = engine();
    let mut editor = plain_editor(TextStyle::default(), layout_no_grid(), "ab");
    editor.set_width(Some(500.0));
    editor.move_to_offset(&mut huozi, scalar_offset(2));

    let before = editor.generation();
    editor.set_compose("xy", Some((1, 1)));
    assert_ne!(before, editor.generation());
    assert_eq!("abxy", editor.raw_text());
    assert!(editor.text() == "ab");
    assert_eq!(Some(text_range(2, 4)), editor.compose_range());
    assert_eq!(Some(text_range(2, 4)), editor.raw_compose());
    assert!(editor.is_composing());
    assert_eq!(None, editor.selected_text());
    assert_eq!(scalar_offset(3), editor.raw_selection().focus().offset());

    {
        let view = editor.layout(&mut huozi);
        let rich_text = &view.result().input.rich_text;
        assert_eq!(1, rich_text.len());
        assert_eq!(text_range(2, 4), rich_text[0].range);
        assert!(
            rich_text[0]
                .layers
                .iter()
                .any(|layer| matches!(layer.kind, RichTextLayerKind::Underline { .. }))
        );
        assert!(view.cursor_geometry(1.0).is_some());
        let focus = view.cursor_geometry(0.0).unwrap();
        let area = view.ime_cursor_area();
        assert!(area.left >= 0.0);
        assert!(area.right <= 500.0);
        assert!(area.left <= focus.left);
        assert!(area.right >= focus.right);
        assert_eq!(focus.top, area.top);
        assert_eq!(focus.bottom, area.bottom);
    }

    editor.set_compose("xy", None);
    {
        let view = editor.layout(&mut huozi);
        assert!(view.cursor_geometry(1.0).is_none());
        let area = view.ime_cursor_area();
        assert!(area.right > area.left);
        assert!(view.selected_text_for_copy().is_none());
    }
    editor.finish_compose();
    assert!(!editor.is_composing());
    assert_eq!("abxy", editor.raw_text());
    assert!(editor.text() == "abxy");
    {
        let view = editor.layout(&mut huozi);
        assert!(view.result().input.rich_text.is_empty());
        assert!(view.cursor_geometry(1.0).is_some());
    }

    editor.set_text("ab");
    editor.move_to_offset(&mut huozi, scalar_offset(2));
    editor.set_compose("cd", Some((2, 2)));
    editor.select_range(&mut huozi, text_range(2, 4));
    editor.delete_selection();
    assert_eq!("ab", editor.raw_text());
    assert!(!editor.is_composing());

    editor.set_compose("pq", Some((1, 1)));
    editor.clear_compose();
    assert_eq!("ab", editor.raw_text());
    assert_eq!(None, editor.compose_range());
    assert_eq!(scalar_offset(2), editor.raw_selection().focus().offset());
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
        "{context}: segment spans"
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
fn plain_editor_render_matches_layout_plain() {
    let mut huozi = engine();
    let text_style = TextStyle {
        font_size: 24.0,
        fill_color: Color::from_rgba8(0x12, 0x34, 0x56, 0xff),
        stroke: Some(StrokeStyle {
            stroke_color: Color::from_rgba8(0x9a, 0xbc, 0xde, 0xff),
            stroke_width: 1.5,
        }),
        shadow: Some(ShadowStyle {
            shadow_color: Color::from_rgba8(0x11, 0x22, 0x33, 0x80),
            shadow_offset_x: 1.0,
            shadow_offset_y: 1.5,
            shadow_blur: 2.0,
            shadow_width: 1.0,
        }),
        ..TextStyle::default()
    };
    let text = "提椠 tiqian\n第二段 mixed 文字与 emoji 🙂 和标点，测试换行与对齐。";
    let base_layout_style = LayoutStyle {
        box_width: Some(240.0),
        line_height: 1.4,
        indent: FirstLineIndent::Fixed(1.0),
        align: ParagraphAlignment::Start,
        line_length_grid: LineLengthGrid::with_enabled(true),
        ..LayoutStyle::default()
    };
    let clipped_layout_style = LayoutStyle {
        box_height: Some(60.0),
        ..base_layout_style.clone()
    };

    for (index, layout_style) in [base_layout_style, clipped_layout_style]
        .into_iter()
        .enumerate()
    {
        let mut editor = plain_editor(text_style.clone(), layout_style.clone(), text);
        if layout_style.box_height.is_some() {
            let view = editor.layout(&mut huozi);
            assert!(view.result().lines.len() > 1);
            assert!(view.result().size.height > 60.0);
        }
        let rendered = {
            let view = editor.layout(&mut huozi);
            view.render(&mut huozi, ColorSpace::SRGB)
        };
        let mut expected = huozi
            .layout_plain(
                &vec![Segment::dummy(text)],
                &layout_style,
                &text_style,
                ColorSpace::SRGB,
            )
            .unwrap();
        if layout_style.box_height.is_some() {
            // 静态布局保留第二行。编辑器保留段宽，但只绘制完整的第一行。
            assert_eq!(67, expected.height);
            assert!(expected.truncated);
            assert!(!rendered.truncated);
            expected.height = 34;
            expected
                .glyphs
                .retain(|unit| matches!(unit, UnitVertices::Text(text) if text.row == 0));
        }
        assert_outputs_equal(&expected, &rendered, &format!("case {index}"));
    }
}
