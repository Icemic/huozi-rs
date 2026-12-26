//! 富文本布局输出的公开行为：逐字编号、连续范围、多段组合与来源 span。

use huozi::{
    FontSource, Huozi,
    glyph_vertices::{DecorationShape, TextRole, UnitVertices},
    layout::{ColorSpace, Ellipsis, EllipsisDirection, LayoutStyle, LineLengthGrid, TextWrapMode},
    parser::{Segment, SegmentId, TextStyle},
};
use std::collections::HashMap;

const CJK_FONT: &[u8] = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");

fn engine() -> Huozi {
    Huozi::new(vec![FontSource::new(CJK_FONT.to_vec())]).unwrap()
}

fn layout(text: &str, layout_style: &LayoutStyle) -> huozi::layout::RichTextLayoutOutput {
    engine()
        .layout_parse(
            &vec![Segment::dummy(text)],
            layout_style,
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap()
}

fn layout_with_id(id: SegmentId, text: &str) -> huozi::layout::RichTextLayoutOutput {
    engine()
        .layout_parse(
            &vec![Segment {
                id: Some(id),
                content: text.into(),
            }],
            &LayoutStyle::default(),
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap()
}

fn position(element: &UnitVertices) -> (u32, u32) {
    match element {
        UnitVertices::Text(text) => (text.row, text.col),
        UnitVertices::Background(background) => (background.row, background.col),
        UnitVertices::Line(line) => (line.row, line.col),
        UnitVertices::Decoration(decoration) => (decoration.row, decoration.col),
        UnitVertices::InlineObject(object) => (object.row, object.col),
    }
}

fn backgrounds(
    output: &huozi::layout::RichTextLayoutOutput,
) -> Vec<&huozi::glyph_vertices::BackgroundVertices> {
    output
        .glyphs
        .iter()
        .filter_map(|element| match element {
            UnitVertices::Background(background) => Some(background),
            _ => None,
        })
        .collect()
}

fn lines(
    output: &huozi::layout::RichTextLayoutOutput,
) -> Vec<&huozi::glyph_vertices::LineVertices> {
    output
        .glyphs
        .iter()
        .filter_map(|element| match element {
            UnitVertices::Line(line) => Some(line),
            _ => None,
        })
        .collect()
}

fn decorations(
    output: &huozi::layout::RichTextLayoutOutput,
) -> Vec<&huozi::glyph_vertices::DecorationVertices> {
    output
        .glyphs
        .iter()
        .filter_map(|element| match element {
            UnitVertices::Decoration(decoration) => Some(decoration),
            _ => None,
        })
        .collect()
}

fn text_positions(output: &huozi::layout::RichTextLayoutOutput) -> Vec<(u32, u32)> {
    output
        .glyphs
        .iter()
        .filter(|element| matches!(element, UnitVertices::Text(_)))
        .map(position)
        .collect()
}

/// 一段背景填充层的颜色；没有填充顶点时为 `None`。
fn fill_color(background: &huozi::glyph_vertices::BackgroundVertices) -> Option<[f32; 4]> {
    background.vertices.fill.first().map(|vertex| vertex.color)
}

/// 一段背景填充层的横向范围；没有填充顶点时为 `None`。
fn fill_span(background: &huozi::glyph_vertices::BackgroundVertices) -> Option<(f32, f32)> {
    let mut span: Option<(f32, f32)> = None;
    for vertex in &background.vertices.fill {
        let x = vertex.position[0];
        span = Some(match span {
            Some((left, right)) => (left.min(x), right.max(x)),
            None => (x, x),
        });
    }
    span
}

fn nowrap(width: f64, marker: &str) -> LayoutStyle {
    LayoutStyle {
        box_width: Some(width),
        line_length_grid: LineLengthGrid::with_enabled(false),
        text_wrap: TextWrapMode::NoWrap,
        inline_ellipsis: Some(Ellipsis::new(marker)),
        ..Default::default()
    }
}

#[test]
fn ellipsis_without_body_uses_column_zero_and_default_paints() {
    let mut huozi = engine();
    let style = TextStyle {
        fill_color: csscolorparser::Color::from_rgba8(255, 0, 0, 255),
        ..Default::default()
    };
    let output = huozi
        .layout_parse(
            &vec![Segment {
                id: Some(SegmentId::Lite(7)),
                content: "[span size=48 color=#00FF00]甲乙[/span]".into(),
            }],
            &nowrap(32.0, "末"),
            &style,
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert_eq!(vec![(0, 0)], text_positions(&output));
    let UnitVertices::Text(marker) = &output.glyphs[0] else {
        panic!()
    };
    assert_eq!([1.0, 0.0, 0.0, 1.0], marker.fill[0].color);
    assert_eq!(TextRole::Ellipsis, marker.role);
    assert_eq!(32, marker.width);
    assert!(output.segment_glyph_spans.is_empty());
    assert!(output.interactions.is_empty());
}

#[test]
fn ellipsis_is_one_unsourced_column_between_two_ranges_of_one_segment() {
    let output = engine()
        .layout_parse(
            &vec![Segment {
                id: Some(SegmentId::Lite(9)),
                content: "甲乙丙丁\n戊".into(),
            }],
            &nowrap(96.0, "更多"),
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap();
    assert_eq!(
        vec![(0, 0), (0, 1), (0, 1), (1, 0)],
        text_positions(&output)
    );
    let spans = &output.segment_glyph_spans;
    assert_eq!(2, spans.len());
    assert_eq!(0..1, spans[0].glyph_range);
    assert_eq!(3..4, spans[1].glyph_range);
    assert!(spans.iter().all(|s| s.segment_id == SegmentId::Lite(9)));
}

#[test]
fn ellipsis_replays_western_and_cjk_faces_in_one_column() {
    use huozi::FontSourceKind;
    let mut huozi = Huozi::new(vec![
        FontSource::new(CJK_FONT.to_vec()).with_kind(FontSourceKind::Cjk),
        FontSource::new(include_bytes!("../resources/fonts/InterVariable.ttf").to_vec())
            .with_kind(FontSourceKind::Western),
    ])
    .unwrap();
    let mut render = |s: &str, style: &LayoutStyle| {
        huozi
            .layout_parse(
                &vec![Segment::dummy(s)],
                style,
                &TextStyle::default(),
                ColorSpace::SRGB,
                None,
            )
            .unwrap()
    };
    let reference = render("A末", &LayoutStyle::default());
    let output = render("甲乙丙", &nowrap(64.0, "A末"));
    assert_eq!(vec![(0, 0), (0, 0)], text_positions(&output));
    assert_eq!(2, reference.glyphs.len());
    for (glyph, original) in output.glyphs.iter().zip(&reference.glyphs) {
        let (UnitVertices::Text(glyph), UnitVertices::Text(original)) = (glyph, original) else {
            panic!()
        };
        assert_eq!(TextRole::Ellipsis, glyph.role);
        assert_eq!(TextRole::Body, original.role);
        assert_eq!(original.fill[0].page, glyph.fill[0].page);
        assert_eq!(original.fill[0].tex_coords, glyph.fill[0].tex_coords);
    }
}

#[test]
fn ellipsis_inherits_only_the_last_kept_text_inside_a_link() {
    let output = layout(
        "[link id=show target=a][span color=#00FF00]甲[/span][span color=#FF0000]乙[/span][span color=#0000FF]丙丁[/span][/link]",
        &nowrap(96.0, "末"),
    );
    assert_eq!(3, output.glyphs.len());
    let UnitVertices::Text(marker) = &output.glyphs[2] else {
        panic!()
    };
    assert_eq!(TextRole::Ellipsis, marker.role);
    assert_eq!([1.0, 0.0, 0.0, 1.0], marker.fill[0].color);
    assert_eq!(2, output.interactions[0].areas.len());
    assert_eq!(64.0, output.interactions[0].areas[1].rect.right);
}

#[test]
fn ellipsis_rect_excludes_script_spacing_and_allows_negative_offset_overflow() {
    let style = LayoutStyle {
        inline_ellipsis: Some(Ellipsis::new("A").offset(-32.0)),
        ..nowrap(64.0, "")
    };
    let output = layout("甲乙丙丁", &style);
    let rect = output.ellipses[0].rect;
    assert!(rect.left > 64.0, "{rect:?}");
    assert!(rect.right <= 96.0);
    let UnitVertices::Text(marker) = &output.glyphs[2] else {
        panic!()
    };
    assert_eq!(rect.left.round() as u32, marker.x);
    assert_eq!(rect.width().round() as u32, marker.width);
}

#[test]
fn ellipsis_metadata_distinguishes_zero_width_missing_and_literal_markers() {
    let literal = layout("……", &LayoutStyle::default());
    assert!(!literal.truncated);
    assert!(literal.ellipses.is_empty());
    assert!(!literal.glyphs.is_empty());
    assert!(
        literal
            .glyphs
            .iter()
            .all(|element| matches!(element, UnitVertices::Text(t) if t.role == TextRole::Body))
    );
    let empty = layout("甲乙丙", &nowrap(64.0, ""));
    assert!(empty.truncated);
    assert_eq!(1, empty.ellipses.len());
    assert_eq!(EllipsisDirection::Inline, empty.ellipses[0].direction);
    assert_eq!(64.0, empty.ellipses[0].rect.left);
    assert_eq!(0.0, empty.ellipses[0].rect.width());
    assert_eq!(2, empty.glyphs.len());
    let too_wide_inline = layout("甲乙丙", &nowrap(64.0, "放不下"));
    assert!(!too_wide_inline.truncated);
    assert!(too_wide_inline.ellipses.is_empty());
    for style in [
        LayoutStyle {
            max_lines: Some(1),
            block_ellipsis: Some(Ellipsis::new("放不下")),
            ..nowrap(64.0, "…")
        },
        LayoutStyle {
            max_lines: Some(1),
            ..Default::default()
        },
        LayoutStyle {
            max_lines: Some(0),
            ..Default::default()
        },
        LayoutStyle {
            box_height: Some(47.0),
            block_ellipsis: Some(Ellipsis::new("…")),
            ..Default::default()
        },
        LayoutStyle {
            box_height: Some(0.0),
            ..Default::default()
        },
    ] {
        let output = layout("甲\n乙", &style);
        assert!(output.truncated, "{style:?}");
        assert!(output.ellipses.is_empty());
    }
    let style = LayoutStyle {
        max_lines: Some(1),
        ..Default::default()
    };
    assert!(!layout("甲", &style).truncated);
    assert!(layout("甲[br /]乙", &style).truncated);
}

#[test]
fn ellipsis_records_are_in_document_order_with_offsets_outside_the_rect() {
    let style = LayoutStyle {
        max_lines: Some(3),
        inline_ellipsis: Some(Ellipsis::new("末").offset(-16.0)),
        block_ellipsis: Some(Ellipsis::new("完").offset(32.0)),
        ..nowrap(96.0, "")
    };
    let output = layout("首[br /]甲乙丙丁\n戊己庚辛\n尾", &style);
    assert!(output.truncated);
    assert_eq!(2, output.ellipses.len());
    let first = output.ellipses[0];
    let second = output.ellipses[1];
    assert_eq!(
        (1, EllipsisDirection::Inline, -16.0),
        (first.row, first.direction, first.offset)
    );
    assert_eq!(
        (2, EllipsisDirection::Block, 32.0),
        (second.row, second.direction, second.offset)
    );
    assert_eq!((64.0, 96.0), (first.rect.left, first.rect.right));
    assert_eq!((32.0, 64.0), (second.rect.left, second.rect.right));
    for item in &output.ellipses {
        assert_eq!(item.row as f32 * 48.0, item.rect.top);
        assert_eq!(48.0, item.rect.height());
        let marker = output
            .glyphs
            .iter()
            .find_map(|element| match element {
                UnitVertices::Text(t) if t.role == TextRole::Ellipsis && t.row == item.row => {
                    Some(t)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(item.rect.left, marker.x as f32);
        assert_eq!(item.rect.top, marker.y as f32);
    }
}

#[test]
fn col_advances_per_positioned_cluster() {
    let output = layout("甲乙", &LayoutStyle::default());

    assert_eq!(text_positions(&output), vec![(0, 0), (0, 1)]);
}

/// 输出必须严格按逐字显示顺序排列，使调用方取前缀就是"打印到第 N 个元素"的完整可见状态。
///
/// 顺序是 `(row, col)` 为主序，同一排版单元内按绘制层排列：背景在文字之下，线条与装饰在其上，
/// 行内对象最后。
#[test]
fn glyphs_are_ordered_by_display_sequence() {
    let output = layout(
        "[background color=\"#FFF3BF\" radius=4]甲乙[/background][underline color=\"#1677FF\" thickness=1]丙[/underline][object id=\"icon\" alt=\"图标\" width=16 ascent=12 descent=4 /]丁",
        &LayoutStyle {
            box_width: Some(64.0),
            ..LayoutStyle::default()
        },
    );

    // 同一 (row, col) 的绘制层次序，与固定 paint layer 一致。
    let rank = |element: &UnitVertices| match element {
        UnitVertices::Background(_) => 0,
        UnitVertices::Text(text) => match text.role {
            TextRole::Body | TextRole::Ellipsis => 1,
            TextRole::Ruby | TextRole::Bopomofo => 3,
        },
        UnitVertices::Line(_) | UnitVertices::Decoration(_) => 2,
        UnitVertices::InlineObject(_) => 4,
    };

    // 主序非递减；同一位置的元素必须相邻并按绘制层排列。
    for pair in output.glyphs.windows(2) {
        let (first, second) = (position(&pair[0]), position(&pair[1]));
        assert!(
            first <= second,
            "输出位置不是非递减的：{first:?} 之后是 {second:?}"
        );
        if first == second {
            assert!(
                rank(&pair[0]) <= rank(&pair[1]),
                "同一位置 {first:?} 的绘制层顺序不符：{} 之后是 {}",
                rank(&pair[0]),
                rank(&pair[1])
            );
        }
    }

    // 逐字推进时，一个字出现之前它的背景必定已经出现，不会留下悬空的文字。
    let end_of = |target: (u32, u32), background: bool| {
        output
            .glyphs
            .iter()
            .position(|element| {
                let same_kind = matches!(element, UnitVertices::Background(_)) == background;
                same_kind && position(element) == target
            })
            .map(|index| index + 1)
    };
    let background_end = end_of((0, 0), true).expect("第一个字的背景");
    let text_end = end_of((0, 0), false).expect("第一个字的正文");
    assert!(
        background_end <= text_end,
        "第一个字的背景在第 {background_end} 个元素，文字却在第 {text_end} 个元素"
    );
}

#[test]
fn background_fragments_share_the_cluster_position() {
    let output = layout(
        "[background color=\"#FFF3BF\" radius=4]甲乙[/background]丙",
        &LayoutStyle::default(),
    );
    let fragments = backgrounds(&output);
    let texts = text_positions(&output);

    assert_eq!(texts, vec![(0, 0), (0, 1), (0, 2)]);
    assert_eq!(fragments.len(), 2);
    // 每个背景片段与它所属 cluster 的文字共用同一组编号，后面的文字才递增。
    assert_eq!(position(&output.glyphs[0]), (0, 0));
    assert_eq!((fragments[0].row, fragments[0].col), (0, 0));
    assert_eq!((fragments[1].row, fragments[1].col), (0, 1));
}

#[test]
fn adjacent_ranges_do_not_merge() {
    let output = layout(
        "[background color=\"#FFF3BF\" radius=4]甲乙[/background][background color=\"#BAE6FD\" radius=4]丙丁[/background]",
        &LayoutStyle::default(),
    );
    let fragments = backgrounds(&output);

    assert_eq!(fragments.len(), 4);
    // 两个相邻但来源不同的范围不会合并：各段保留自己范围的填充色。
    let colors = fragments
        .iter()
        .map(|fragment| fill_color(fragment))
        .collect::<Vec<_>>();
    assert_eq!(colors[0], colors[1], "第一个范围的两段应同色");
    assert_eq!(colors[2], colors[3], "第二个范围的两段应同色");
    assert_ne!(colors[0], colors[2], "不同范围不应被当成同一个图形");
}

#[test]
fn nested_backgrounds_stay_separate() {
    let output = layout(
        "[background color=\"#FFF3BF\" radius=4]甲[background color=\"#BAE6FD\" radius=4]乙[/background]丙[/background]",
        &LayoutStyle::default(),
    );
    let fragments = backgrounds(&output);

    // 内层把外层切成前后两段，但两者仍是同一个 authored range；内层是另一个范围。
    assert_eq!(fragments.len(), 3);
    let colors = fragments
        .iter()
        .map(|fragment| fill_color(fragment))
        .collect::<Vec<_>>();
    assert_eq!(colors[0], colors[2], "外层被切成的两段应同色");
    assert_ne!(colors[0], colors[1], "内层不应与外层同色");
}

#[test]
fn a_range_crossing_lines_covers_each_line() {
    let style = LayoutStyle {
        box_width: Some(64.0),
        ..LayoutStyle::default()
    };
    let output = layout(
        "[background color=\"#FFF3BF\" radius=4]甲乙丙丁[/background]",
        &style,
    );
    let fragments = backgrounds(&output);

    // 字号 32、宽度 64 时每行两个 cluster。
    assert_eq!(fragments.len(), 4);
    let rows: std::collections::HashSet<_> =
        fragments.iter().map(|fragment| fragment.row).collect();
    assert_eq!(rows.len(), 2);
    // 每行的 col 从 0 重新开始。
    assert_eq!(
        fragments
            .iter()
            .map(|fragment| (fragment.row, fragment.col))
            .collect::<Vec<_>>(),
        vec![(0, 0), (0, 1), (1, 0), (1, 1)]
    );
    // 每行的两段拼起来是一条完整的行内背景：后一段从上一段结束处继续。
    for row in [0, 1] {
        let line: Vec<_> = fragments
            .iter()
            .filter(|fragment| fragment.row == row)
            .collect();
        let first = fill_span(line[0]).expect("第一段应有填充顶点");
        let second = fill_span(line[1]).expect("第二段应有填充顶点");
        assert!(
            (first.1 - second.0).abs() <= 0.01 || first.1 <= second.0,
            "第 {row} 行的两段应首尾相接：{first:?} 与 {second:?}"
        );
        assert!(
            first.0 < first.1 && second.0 < second.1,
            "每段应有宽度的顶点"
        );
    }
}

#[test]
fn line_fragments_reuse_the_resolved_center_line() {
    let output = layout(
        "[underline color=\"#1677FF\" thickness=1 pattern=dashed dashLength=3 gapLength=2]甲乙丙[/underline]",
        &LayoutStyle::default(),
    );
    let fragments = lines(&output);

    assert_eq!(fragments.len(), 3);
    assert!(
        fragments
            .iter()
            .all(|fragment| fragment.line_y == fragments[0].line_y)
    );
    // 片段平铺同一条连续线段，且各自都有顶点。
    assert_eq!(fragments[0].left, fragments[0].left.min(fragments[1].left));
    assert!(fragments[1].left >= fragments[0].right);
    assert!(fragments[2].left >= fragments[1].right);
    assert!(
        fragments
            .iter()
            .all(|fragment| !fragment.vertices.fill.is_empty()
                || !fragment.vertices.shadow.is_empty()),
        "每段都应有顶点"
    );
}

#[test]
fn decorations_use_tiqian_geometry() {
    let output = layout(
        "[emphasis]甲[/emphasis][properNoun]乙[/properNoun][bookTitle]丙[/bookTitle][mourning]丁[/mourning]",
        &LayoutStyle::default(),
    );
    let decorations = decorations(&output);

    let dots: Vec<_> = decorations
        .iter()
        .filter(|decoration| matches!(decoration.shape, DecorationShape::Dot { .. }))
        .collect();
    assert_eq!(dots.len(), 1);
    match dots[0].shape {
        DecorationShape::Dot { diameter, .. } => assert!(diameter > 0.0),
        _ => unreachable!(),
    }

    // 专名号与书名号是中心线，示亡号是完整矩形。
    assert!(decorations.iter().any(|decoration| matches!(
        decoration.shape,
        DecorationShape::Frame { top, bottom, .. } if top == bottom
    )));
    assert!(decorations.iter().any(|decoration| matches!(
        decoration.shape,
        DecorationShape::Frame { top, bottom, .. } if bottom > top
    )));
    // 书名号提供波浪参数，其余装饰为 `None`。
    assert_eq!(
        decorations
            .iter()
            .filter(|decoration| decoration.wave.is_some())
            .count(),
        1
    );
}

#[test]
fn inline_object_takes_one_col_and_carries_its_key() {
    let output = layout(
        "甲[object id=\"icon\" alt=\"图标\" width=16 ascent=12 descent=4 /]乙",
        &LayoutStyle::default(),
    );

    let object = output
        .glyphs
        .iter()
        .find_map(|element| match element {
            UnitVertices::InlineObject(object) => Some(object),
            _ => None,
        })
        .expect("rich text with an object must output an inline object");
    assert_eq!(object.id.as_deref(), Some("icon"));
    assert_eq!(object.alt, "图标");
    // 对象占一个 col，因此第二个文字在其之后。
    assert_eq!((object.row, object.col), (0, 1));
    assert_eq!(text_positions(&output), vec![(0, 0), (0, 2)]);
}

#[test]
fn object_without_id_still_lays_out() {
    let output = layout(
        "甲[object alt=\"图标\" width=16 ascent=12 descent=4 /]乙",
        &LayoutStyle::default(),
    );
    let object = output
        .glyphs
        .iter()
        .find_map(|element| match element {
            UnitVertices::InlineObject(object) => Some(object),
            _ => None,
        })
        .expect("object must still be output without an id");
    assert!(object.id.is_none());
    assert!(output.interactions.is_empty());
}

#[test]
fn ruby_and_bopomofo_follow_their_base_cluster() {
    let output = layout(
        "[ruby text=\"tí qiàn\"]提[/ruby][bopomofo text=\"ㄑㄧㄢˋ\"]椠[/bopomofo]",
        &LayoutStyle::default(),
    );

    let ruby: Vec<_> = output
        .glyphs
        .iter()
        .filter_map(|element| match element {
            UnitVertices::Text(text) if text.role == huozi::glyph_vertices::TextRole::Ruby => {
                Some(text)
            }
            _ => None,
        })
        .collect();
    let bopomofo: Vec<_> = output
        .glyphs
        .iter()
        .filter_map(|element| match element {
            UnitVertices::Text(text) if text.role == huozi::glyph_vertices::TextRole::Bopomofo => {
                Some(text)
            }
            _ => None,
        })
        .collect();

    assert!(!ruby.is_empty(), "ruby glyphs must be replayed");
    assert!(!bopomofo.is_empty(), "bopomofo glyphs must be replayed");
    assert!(ruby.iter().all(|text| (text.row, text.col) == (0, 0)));
    assert!(bopomofo.iter().all(|text| (text.row, text.col) == (0, 1)));
}

#[test]
fn multiple_paragraphs_accumulate_rows_and_offsets() {
    let output = layout("甲[br /]乙[br /]丙", &LayoutStyle::default());
    let text_positions: Vec<_> = output
        .glyphs
        .iter()
        .filter_map(|element| match element {
            UnitVertices::Text(text) => Some((text.row, text.y, text.fill[0].position[1])),
            _ => None,
        })
        .collect();

    assert_eq!(text_positions.len(), 3);
    assert_eq!(text_positions[0].0, 0);
    assert_eq!(text_positions[1].0, 1);
    assert_eq!(text_positions[2].0, 2);
    assert!(text_positions[1].2 > text_positions[0].2);
    assert!(text_positions[2].2 > text_positions[1].2);
}

#[test]
fn consecutive_breaks_produce_a_blank_row() {
    let output = layout("甲[br /][br /]乙", &LayoutStyle::default());

    // 空段不产生元素，但占一行高度。
    assert_eq!(text_positions(&output), vec![(0, 0), (2, 0)]);
}

#[test]
fn document_never_skips_a_tall_middle_paragraph() {
    for middle in ["[link id=tall target=b]乙[/link]", ""] {
        let text = format!(
            "甲[br lineHeight=80 /]{middle}[br lineHeight=48 /][link id=late target=c]丙[/link]"
        );
        let style = LayoutStyle {
            box_height: Some(96.0),
            ..Default::default()
        };
        let partial = layout(&text, &style);
        assert!(partial.truncated);
        assert_eq!(128, partial.height);
        assert_eq!(usize::from(!middle.is_empty()), partial.interactions.len());
        assert!(partial.interactions.iter().all(|link| link.id == "tall"));
        let stopped = layout(
            &text,
            &LayoutStyle {
                block_ellipsis: Some(Ellipsis::new("末")),
                ..style
            },
        );
        assert_eq!(48, stopped.height);
        assert!(stopped.interactions.is_empty());
        assert_eq!(vec![(0, 0), (0, 1)], text_positions(&stopped));
        assert_eq!(0, stopped.ellipses[0].row);
    }
}

#[test]
fn partial_line_keeps_its_geometry_only_without_block_ellipsis() {
    for text in ["甲\n乙\n丙", "甲[br /]乙[br /]丙"] {
        let full = layout(text, &LayoutStyle::default());
        for (height, count) in [(0, 0), (1, 1), (48, 1), (49, 2), (120, 3), (144, 3)] {
            let style = LayoutStyle {
                box_height: Some(height as f64),
                ..Default::default()
            };
            let partial = layout(text, &style);
            assert_eq!(count, partial.glyphs.len(), "{text}, {height}");
            assert_eq!(count as u32 * 48, partial.height);
            assert_eq!(height < 144, partial.truncated);
            for (actual, original) in partial.glyphs.iter().zip(&full.glyphs) {
                let (UnitVertices::Text(a), UnitVertices::Text(b)) = (actual, original) else {
                    panic!()
                };
                assert_eq!(a.fill[0].position, b.fill[0].position);
                assert_eq!((a.y, a.height), (b.y, b.height));
            }
            let block = layout(
                text,
                &LayoutStyle {
                    block_ellipsis: Some(Ellipsis::new("末")),
                    ..style
                },
            );
            assert_eq!(height / 48 * 48, block.height);
            assert_eq!(height < 144, block.truncated);
            assert_eq!(
                usize::from((48..144).contains(&height)),
                block.ellipses.len()
            );
        }
    }
}

#[test]
fn document_limits_match_hard_breaks_including_link_geometry() {
    for (max_lines, box_height) in [(Some(2), None), (None, Some(96.0)), (Some(3), Some(120.0))] {
        let style = LayoutStyle {
            box_width: Some(128.0),
            max_lines,
            box_height,
            block_ellipsis: Some(Ellipsis::new("末")),
            ..Default::default()
        };
        let single = layout("甲\n[link id=b target=b]乙[/link]\n丙", &style);
        let multi = layout("甲[br /][link id=b target=b]乙[/link][br /]丙", &style);
        assert!(multi.truncated);
        assert_eq!(96, multi.height);
        assert_eq!(vec![(0, 0), (1, 0), (1, 1)], text_positions(&multi));
        assert_eq!(single.ellipses, multi.ellipses);
        assert_eq!(single.interactions, multi.interactions);
        let exact = layout("甲[br /]乙", &style);
        assert!(!exact.truncated);
        assert!(exact.ellipses.is_empty());
    }
}

#[test]
fn document_commits_previous_before_truncating_inside_the_next_paragraph() {
    let sample = "甲\n乙[br blockEllipsis=更多 /][link id=visible target=v]丙[/link]\n丁[br lineHeight=24 /][size=16]戊[/size]";
    for (max_lines, box_height) in [(Some(3), 240.0), (None, 168.0)] {
        let output = layout(
            sample,
            &LayoutStyle {
                box_width: Some(128.0),
                box_height: Some(box_height),
                max_lines,
                block_ellipsis: Some(Ellipsis::new("末")),
                ..Default::default()
            },
        );
        assert!(output.truncated);
        assert_eq!(144, output.height);
        assert_eq!(
            vec![(0, 0), (1, 0), (2, 0), (2, 1), (2, 1)],
            text_positions(&output)
        );
        assert_eq!(1, output.ellipses.len());
        assert_eq!(2, output.ellipses[0].row);
        assert_eq!(64.0, output.ellipses[0].rect.width());
        assert_eq!(1, output.interactions.len());
        assert_eq!(96.0, output.interactions[0].areas[0].rect.top);
    }
}

#[test]
fn document_uses_actual_next_line_height_and_previous_marker() {
    let style = LayoutStyle {
        box_width: Some(160.0),
        box_height: Some(120.0),
        block_ellipsis: Some(Ellipsis::new("末")),
        ..Default::default()
    };
    let prefix = "甲[br blockEllipsis=更多 blockEllipsisOffset=16 /]乙";
    let exact = layout(
        &format!("{prefix}[br lineHeight=24 /][size=16]丙[/size]"),
        &style,
    );
    assert_eq!(120, exact.height);
    assert_eq!(vec![(0, 0), (1, 0), (2, 0)], text_positions(&exact));
    assert!(!exact.truncated);
    assert!(exact.ellipses.is_empty());
    for suffix in [
        "[br lineHeight=25 blockEllipsis=新 /][size=16]丙[/size]",
        "[br lineHeight=25 clearBlockEllipsis=true /][size=16]丙[/size]",
        "[br lineHeight=24 /][object id=large width=40 ascent=60 descent=16 alt=图 /]",
        "[br lineHeight=25 /]",
    ] {
        let hidden = layout(&format!("{prefix}{suffix}"), &style);
        assert!(hidden.truncated, "{suffix}");
        assert_eq!(96, hidden.height);
        assert_eq!(
            vec![(0, 0), (1, 0), (1, 1), (1, 1)],
            text_positions(&hidden)
        );
        assert!(hidden.interactions.is_empty());
        assert_eq!(1, hidden.ellipses.len());
        let marker = hidden.ellipses[0];
        assert_eq!(
            (1, 16.0, 64.0, 48.0),
            (
                marker.row,
                marker.offset,
                marker.rect.width(),
                marker.rect.top
            )
        );
    }
    let disabled = layout(
        "甲[br clearBlockEllipsis=true /]乙[br blockEllipsis=新 /]丙",
        &style,
    );
    assert!(disabled.ellipses.is_empty());
    assert_eq!(96, disabled.height);
    assert!(disabled.truncated);
}

#[test]
fn document_retry_replaces_inline_from_original_input_and_commits_sources_once() {
    let mut huozi = engine();
    let segments = vec![
        Segment {
            id: Some(SegmentId::Lite(1)),
            content: "[background]首[/background][br /]".into(),
        },
        Segment {
            id: Some(SegmentId::Lite(2)),
            content: "[link id=l target=t]甲乙丙丁[/link][br /]尾".into(),
        },
    ];
    let mut render = |height, block: &str| {
        huozi
            .layout_parse(
                &segments,
                &LayoutStyle {
                    box_height: Some(height),
                    block_ellipsis: Some(Ellipsis::new(block)),
                    ..nowrap(96.0, "更多")
                },
                &TextStyle::default(),
                ColorSpace::SRGB,
                None,
            )
            .unwrap()
    };
    let full = render(144.0, "末");
    assert_eq!(EllipsisDirection::Inline, full.ellipses[0].direction);
    assert_eq!(1, full.interactions[0].areas.len());
    assert_eq!(144, full.height);
    let retry = render(120.0, "末");
    let direct = render(96.0, "末");
    assert_eq!(direct.ellipses, retry.ellipses);
    assert_eq!(direct.interactions, retry.interactions);
    assert_eq!(
        format!("{:?}", direct.glyphs),
        format!("{:?}", retry.glyphs)
    );
    assert_eq!(1, retry.ellipses.len());
    assert_eq!(EllipsisDirection::Block, retry.ellipses[0].direction);
    assert_eq!(2, retry.interactions[0].areas.len());
    assert_eq!(2, retry.segment_glyph_spans.len());
    assert_eq!(0..2, retry.segment_glyph_spans[0].glyph_range);
    assert_eq!(2..4, retry.segment_glyph_spans[1].glyph_range);
    assert_eq!(SegmentId::Lite(2), retry.segment_glyph_spans[1].segment_id);
    let missing = render(120.0, "标记太长");
    assert!(missing.truncated);
    assert!(missing.ellipses.is_empty());
    assert_eq!(4, missing.interactions[0].areas.len());
    assert_eq!(96, missing.height);
}

#[test]
fn document_empty_target_uses_its_own_alignment_and_counts_once() {
    for (max_lines, box_height) in [(Some(2), None), (None, Some(96.0)), (None, Some(120.0))] {
        let style = LayoutStyle {
            box_width: Some(160.0),
            max_lines,
            box_height,
            block_ellipsis: Some(Ellipsis::new("末")),
            ..Default::default()
        };
        let blank = layout("甲[br blockIndent=1 align=center /][br /]乙", &style);
        assert_eq!(96, blank.height);
        assert_eq!(vec![(0, 0), (1, 0)], text_positions(&blank));
        assert_eq!(1, blank.ellipses.len());
        assert_eq!(
            (1, 80.0, 48.0),
            (
                blank.ellipses[0].row,
                blank.ellipses[0].rect.left,
                blank.ellipses[0].rect.top
            )
        );
        let hard = layout("甲\n[br /]乙", &style);
        let separate = layout("甲[br /][br /]乙", &style);
        assert_eq!(hard.ellipses, separate.ellipses);
        assert_eq!(32.0, separate.ellipses[0].rect.width());
        let terminal = layout("甲[br /]", &style);
        assert!(!terminal.truncated);
        assert!(terminal.ellipses.is_empty());
        assert_eq!(96, terminal.height);
    }
}

#[test]
fn segment_glyph_spans_cover_all_draw_elements() {
    let output = layout_with_id(
        SegmentId::Lite(5),
        "[background color=\"#FFF3BF\" radius=4]甲[/background][underline color=\"#1677FF\"]乙[/underline]",
    );

    assert_eq!(output.segment_glyph_spans.len(), 1);
    let span = &output.segment_glyph_spans[0];
    assert_eq!(span.segment_id, SegmentId::Lite(5));
    assert_eq!(span.glyph_range, 0..output.glyphs.len());
}

#[test]
fn a_segment_that_produces_no_elements_gets_no_span() {
    let output = engine()
        .layout_parse(
            &vec![
                Segment {
                    id: Some(SegmentId::Lite(1)),
                    content: "甲".into(),
                },
                Segment {
                    id: Some(SegmentId::Lite(2)),
                    content: String::new().into(),
                },
            ],
            &LayoutStyle::default(),
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap();

    assert_eq!(output.segment_glyph_spans.len(), 1);
    assert_eq!(output.segment_glyph_spans[0].segment_id, SegmentId::Lite(1));
}

#[test]
fn one_segment_id_appearing_twice_gets_two_spans() {
    let output = engine()
        .layout_parse(
            &vec![
                Segment {
                    id: Some(SegmentId::Lite(1)),
                    content: "甲".into(),
                },
                Segment {
                    id: Some(SegmentId::Lite(2)),
                    content: "乙".into(),
                },
                Segment {
                    id: Some(SegmentId::Lite(1)),
                    content: "丙".into(),
                },
            ],
            &LayoutStyle::default(),
            &TextStyle::default(),
            ColorSpace::SRGB,
            None,
        )
        .unwrap();

    // 同一个 SegmentId 在主序列中不连续时不合并，各自产生一个 span。
    assert_eq!(output.segment_glyph_spans.len(), 3);
    let ids = output
        .segment_glyph_spans
        .iter()
        .map(|span| span.segment_id.clone())
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        vec![SegmentId::Lite(1), SegmentId::Lite(2), SegmentId::Lite(1)]
    );

    // span 平铺整条主序列：下标连续、首尾相接，且不重叠。
    let mut cursor = 0;
    for span in &output.segment_glyph_spans {
        assert_eq!(span.glyph_range.start, cursor);
        assert!(!span.glyph_range.is_empty());
        cursor = span.glyph_range.end;
    }
    assert_eq!(cursor, output.glyphs.len());
}

#[test]
fn link_areas_cover_every_positioned_cluster() {
    let output = layout(
        "[link id=\"a\" target=\"https://example.com\"]甲乙[/link]",
        &LayoutStyle::default(),
    );

    assert_eq!(output.interactions.len(), 1);
    let interaction = &output.interactions[0];
    assert_eq!(interaction.id, "a");
    assert_eq!(interaction.areas.len(), 2);
    for (area, element) in interaction.areas.iter().zip(output.glyphs.iter()) {
        assert_eq!((area.row, area.col), position(element));
        assert!(area.rect.width() > 0.0);
    }
}

#[test]
fn every_line_has_a_positive_height() {
    let output = layout("甲乙丙", &LayoutStyle::default());
    let text = match &output.glyphs[0] {
        UnitVertices::Text(text) => text,
        other => panic!("expected text, got {other:?}"),
    };
    assert!(text.height > 0);
    assert!(text.width > 0);
}

/// 同一批输入重复布局时，元素的变体分布与逐字位置必须稳定。
#[test]
fn repeated_layout_is_stable() {
    let text =
        "[background color=\"#FFF3BF\" radius=4]甲[/background][properNoun]乙[/properNoun]丙";
    let first = layout(text, &LayoutStyle::default());
    let second = layout(text, &LayoutStyle::default());

    let summarize = |output: &huozi::layout::RichTextLayoutOutput| {
        let mut counts = HashMap::new();
        for element in &output.glyphs {
            let name = match element {
                UnitVertices::Text(_) => "text",
                UnitVertices::Background(_) => "background",
                UnitVertices::Line(_) => "line",
                UnitVertices::Decoration(_) => "decoration",
                UnitVertices::InlineObject(_) => "object",
            };
            *counts.entry(name).or_insert(0_usize) += 1;
        }
        (
            counts,
            output.glyphs.iter().map(position).collect::<Vec<_>>(),
            output.width,
            output.height,
        )
    };
    assert_eq!(summarize(&first), summarize(&second));
}

/// 汇总单个绘制元素所有几何层的纵向范围。
fn element_vertical_bounds(element: &UnitVertices) -> (f32, f32) {
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut include = |y: f32| {
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    };
    match element {
        UnitVertices::Text(text) => {
            for vertex in &text.fill {
                include(vertex.position[1]);
            }
            for layer in [text.stroke.as_ref(), text.shadow.as_ref()]
                .into_iter()
                .flatten()
            {
                for vertex in layer {
                    include(vertex.position[1]);
                }
            }
        }
        UnitVertices::Background(background) => {
            include(background.rect.top);
            include(background.rect.bottom);
            for layer in [
                &background.vertices.fill,
                &background.vertices.stroke,
                &background.vertices.shadow,
            ] {
                for vertex in layer {
                    include(vertex.position[1]);
                }
            }
        }
        UnitVertices::Line(line) => {
            include(line.line_y);
            for layer in [
                &line.vertices.fill,
                &line.vertices.stroke,
                &line.vertices.shadow,
            ] {
                for vertex in layer {
                    include(vertex.position[1]);
                }
            }
        }
        UnitVertices::Decoration(decoration) => {
            for layer in [
                &decoration.vertices.fill,
                &decoration.vertices.stroke,
                &decoration.vertices.shadow,
            ] {
                for vertex in layer {
                    include(vertex.position[1]);
                }
            }
        }
        UnitVertices::InlineObject(object) => {
            include(object.rect.top);
            include(object.rect.bottom);
        }
    }
    (min_y, max_y)
}

fn element_kind(element: &UnitVertices) -> &'static str {
    match element {
        UnitVertices::Text(_) => "text",
        UnitVertices::Background(_) => "background",
        UnitVertices::Line(_) => "line",
        UnitVertices::Decoration(_) => "decoration",
        UnitVertices::InlineObject(_) => "object",
    }
}

#[test]
fn later_paragraph_shapes_and_annotations_include_document_y_offset() {
    let layout_style = LayoutStyle {
        box_width: Some(600.0),
        line_height: 1.5,
        ..LayoutStyle::default()
    };
    let decorated = "[background color=#FFF3BF paddingX=4 paddingY=2]甲[underline color=#1677FF]乙[/underline][lineThrough]丙[/lineThrough][/background][emphasis]丁[/emphasis][mourning]戊[/mourning][properNoun]己[/properNoun][bookTitle]庚[/bookTitle][ruby text=\"zhù\"]注[/ruby][bopomofo text=\"ㄅ\"]音[/bopomofo][object id=\"obj\" alt=\"图\" width=16 ascent=12 descent=4 /]辛";
    let first = layout("首段", &layout_style);
    let standalone = layout(decorated, &layout_style);
    let combined = layout(&format!("首段[br /]{decorated}"), &layout_style);
    let p1_count = first.glyphs.len();
    assert_eq!(combined.glyphs.len(), p1_count + standalone.glyphs.len());
    let y_offset = first.height as f32;
    for (combined_element, standalone_element) in
        combined.glyphs[p1_count..].iter().zip(&standalone.glyphs)
    {
        assert_eq!(
            element_kind(combined_element),
            element_kind(standalone_element)
        );
        let (combined_top, combined_bottom) = element_vertical_bounds(combined_element);
        let (standalone_top, standalone_bottom) = element_vertical_bounds(standalone_element);
        assert!(
            (combined_top - (standalone_top + y_offset)).abs() < 0.75
                && (combined_bottom - (standalone_bottom + y_offset)).abs() < 0.75,
            "{} vertical offset mismatch: combined=({combined_top}, {combined_bottom}) standalone=({standalone_top}, {standalone_bottom}) y_offset={y_offset}",
            element_kind(combined_element),
        );
    }
}
