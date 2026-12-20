#![cfg(feature = "editing")]

use huozi::{
    FontSource, Huozi,
    editing::{RichDocument, RichInlineObject, RichParagraph, RichSpan, RichStyleRun},
    layout::FirstLineIndent,
    parser::{InlineObjectBoundary, InlineScopeKind, LineStyle, Segment, TextStyle},
};
use tiqian::core::geometry::{ScalarOffset, text_range};

const TEST_FONT: &[u8] = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");

fn engine() -> Huozi {
    Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap()
}

fn bold_style() -> TextStyle {
    TextStyle {
        font_weight: 700,
        ..TextStyle::default()
    }
}

fn italic_style() -> TextStyle {
    TextStyle {
        italic: true,
        ..TextStyle::default()
    }
}

fn sample_paragraph() -> RichParagraph {
    let mut paragraph = RichParagraph {
        text: "abcd".to_string(),
        ..RichParagraph::default()
    };
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(0, 2),
        style: bold_style(),
    });
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(2, 4),
        style: italic_style(),
    });
    paragraph.spans.push(RichSpan {
        range: text_range(1, 3),
        kind: InlineScopeKind::Underline(LineStyle::default()),
        order: 7,
    });
    paragraph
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
fn from_parsed_text_flattens_scopes_objects_and_paragraphs() {
    let huozi = engine();
    let initial_style = TextStyle::default();
    let sample = "甲[background color=\"#FFF3BF\" paddingX=2 paddingY=1 radius=3]背[underline color=\"#1677FF\" pattern=dashed]下[/underline][/background][lineThrough color=\"#666\"]删[/lineThrough][ruby text=\"tí\"]提[/ruby][bopomofo text=\"ㄑㄧㄢˋ\"]椠[/bopomofo][emphasis]重[/emphasis][mourning]亡[/mourning][properNoun]专[/properNoun][bookTitle]书[/bookTitle][link id=\"l1\" target=\"https://example.com\"]链[/link][technical]技[/technical][code font=\"monospace\" color=\"#1E1E23\" paddingX=4 paddingY=2 radius=3]码[/code][noAutoSpace]排[/noAutoSpace][box start=2 end=3 spacing=narrow]盒[/box][object id=\"obj\" alt=\"图\" width=16 ascent=12 descent=4 /]尾[br indent=2 lineHeight=36 blockIndent=1 /]第二段[br /][br /]末段";
    let parsed = huozi
        .parse_text(&vec![Segment::dummy(sample)], &initial_style, None)
        .unwrap();
    let document = RichDocument::from_parsed_text(&parsed, &initial_style);

    assert_eq!(document.initial_text_style, initial_style);
    assert_eq!(document.paragraphs.len(), 4);
    let first = &document.paragraphs[0];
    assert_eq!(first.text, "甲背下删提椠重亡专书链技码排盒图尾");
    assert_eq!(first.spans.len(), 14);
    assert_eq!(first.objects.len(), 1);
    assert_eq!(first.objects[0].range, text_range(15, 16));
    assert_eq!(first.objects[0].id.as_deref(), Some("obj"));
    assert_eq!(first.objects[0].width, 16.0);
    assert_eq!(first.objects[0].ascent, 12.0);
    assert_eq!(first.objects[0].descent, 4.0);

    let span_ranges: Vec<_> = first
        .spans
        .iter()
        .map(|span| (span.range, span.order))
        .collect();
    let expected_ranges = [
        (1, 3),
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 8),
        (8, 9),
        (9, 10),
        (10, 11),
        (11, 12),
        (12, 13),
        (13, 14),
        (14, 15),
    ];
    assert_eq!(span_ranges.len(), expected_ranges.len());
    for (index, ((range, order), (start, end))) in
        span_ranges.iter().zip(expected_ranges).enumerate()
    {
        assert_eq!(*range, text_range(start, end));
        assert_eq!(*order, index as u64);
    }
    assert!(matches!(
        first.spans[0].kind,
        InlineScopeKind::Background(_)
    ));
    assert!(matches!(first.spans[1].kind, InlineScopeKind::Underline(_)));
    assert!(matches!(
        first.spans[2].kind,
        InlineScopeKind::LineThrough(_)
    ));
    assert!(matches!(first.spans[3].kind, InlineScopeKind::Ruby(_)));
    assert!(matches!(first.spans[4].kind, InlineScopeKind::Ruby(_)));
    assert!(matches!(
        first.spans[5].kind,
        InlineScopeKind::Decoration(_)
    ));
    assert!(matches!(
        first.spans[8].kind,
        InlineScopeKind::Decoration(_)
    ));
    assert!(matches!(first.spans[9].kind, InlineScopeKind::Link { .. }));
    assert!(matches!(first.spans[10].kind, InlineScopeKind::Technical));
    assert!(matches!(
        first.spans[11].kind,
        InlineScopeKind::InlineCode(_)
    ));
    assert!(matches!(
        first.spans[12].kind,
        InlineScopeKind::AutoSpaceSuppressed
    ));
    assert!(matches!(
        first.spans[13].kind,
        InlineScopeKind::InlineBox(_)
    ));

    let code_run = first
        .style_runs
        .iter()
        .find(|run| {
            run.range.start() <= ScalarOffset::new(12) && run.range.end() >= ScalarOffset::new(13)
        })
        .expect("inline code text style run");
    assert_eq!(code_run.style.font_families, vec!["monospace".to_string()]);
    assert!(
        first
            .style_runs
            .windows(2)
            .all(|pair| pair[0].range.end() <= pair[1].range.start())
    );

    let second = &document.paragraphs[1];
    assert_eq!(second.text, "第二段");
    assert_eq!(
        second.paragraph_style.indent,
        Some(FirstLineIndent::Fixed(2.0))
    );
    assert_eq!(second.paragraph_style.line_height, Some(36.0));
    assert_eq!(second.paragraph_style.block_indent, Some(1.0));

    assert_eq!(document.paragraphs[2].text, "");
    assert!(document.paragraphs[2].style_runs.is_empty());
    assert!(document.paragraphs[2].spans.is_empty());
    assert!(document.paragraphs[2].objects.is_empty());
    assert_eq!(document.paragraphs[3].text, "末段");
}

#[test]
fn replace_range_maps_style_runs_spans_and_inheritance() {
    let mut paragraph = sample_paragraph();
    let inserted = paragraph.replace_range(text_range(1, 2), "XY");
    assert_eq!(text_range(1, 3), inserted);
    assert_eq!(paragraph.text, "aXYcd");
    assert_eq!(paragraph.style_runs.len(), 2);
    assert_eq!(paragraph.style_runs[0].range, text_range(0, 3));
    assert_eq!(paragraph.style_runs[0].style, bold_style());
    assert_eq!(paragraph.style_runs[1].range, text_range(3, 5));
    assert_eq!(paragraph.style_runs[1].style, italic_style());
    assert_eq!(paragraph.spans.len(), 1);
    assert_eq!(paragraph.spans[0].range, text_range(1, 4));
    assert_eq!(paragraph.spans[0].order, 7);

    let mut boundary_insert = sample_paragraph();
    let inserted = boundary_insert.replace_range(text_range(2, 2), "Z");
    assert_eq!(text_range(2, 3), inserted);
    assert_eq!(boundary_insert.text, "abZcd");
    assert_eq!(boundary_insert.style_runs[0].range, text_range(0, 3));
    assert_eq!(boundary_insert.style_runs[0].style, bold_style());
    assert_eq!(boundary_insert.style_runs[1].range, text_range(3, 5));
    assert_eq!(boundary_insert.style_runs[1].style, italic_style());
    assert_eq!(boundary_insert.spans[0].range, text_range(1, 4));

    let mut start_insert = sample_paragraph();
    let inserted = start_insert.replace_range(text_range(0, 0), "X");
    assert_eq!(text_range(0, 1), inserted);
    assert_eq!(start_insert.text, "Xabcd");
    assert_eq!(start_insert.style_runs[0].range, text_range(0, 3));
    assert_eq!(start_insert.style_runs[0].style, bold_style());
    assert_eq!(start_insert.style_runs[1].range, text_range(3, 5));
    assert_eq!(start_insert.style_runs[1].style, italic_style());
    assert_eq!(start_insert.spans[0].range, text_range(2, 4));

    let mut gap_insert = RichParagraph {
        text: "abcd".to_string(),
        ..RichParagraph::default()
    };
    gap_insert.style_runs.push(RichStyleRun {
        range: text_range(1, 4),
        style: italic_style(),
    });
    gap_insert.replace_range(text_range(0, 2), "Z");
    assert_eq!(gap_insert.text, "Zcd");
    assert_eq!(gap_insert.style_runs.len(), 1);
    assert_eq!(gap_insert.style_runs[0].range, text_range(1, 3));
    assert_eq!(gap_insert.style_runs[0].style, italic_style());

    let mut across_runs = sample_paragraph();
    across_runs.replace_range(text_range(1, 3), "ZZ");
    assert_eq!(across_runs.text, "aZZd");
    assert_eq!(across_runs.style_runs.len(), 2);
    assert_eq!(across_runs.style_runs[0].range, text_range(0, 3));
    assert_eq!(across_runs.style_runs[0].style, bold_style());
    assert_eq!(across_runs.style_runs[1].range, text_range(3, 4));
    assert_eq!(across_runs.style_runs[1].style, italic_style());
    assert_eq!(across_runs.spans[0].range, text_range(1, 3));
}

#[test]
fn replace_range_handles_objects_atomically() {
    let mut paragraph = RichParagraph {
        text: "图标b".to_string(),
        ..RichParagraph::default()
    };
    paragraph.objects.push(object(text_range(0, 2), "icon"));

    let partial = paragraph.clone();
    let mut removed = partial.clone();
    let inserted = removed.replace_range(text_range(0, 1), "");
    assert_eq!(text_range(0, 0), inserted);
    assert_eq!(removed.text, "b");
    assert!(removed.objects.is_empty());

    let mut replaced = partial.clone();
    replaced.replace_range(text_range(1, 1), "Q");
    assert_eq!(replaced.text, "图标Qb");
    assert_eq!(replaced.objects.len(), 1);
    assert_eq!(replaced.objects[0].range, text_range(0, 2));

    let mut replace_after = partial.clone();
    replace_after.replace_range(text_range(2, 3), "X");
    assert_eq!(replace_after.text, "图标X");
    assert_eq!(replace_after.objects[0].range, text_range(0, 2));

    let mut delete_after = partial;
    delete_after.replace_range(text_range(2, 3), "");
    assert_eq!(delete_after.text, "图标");
    assert_eq!(delete_after.objects[0].range, text_range(0, 2));
}

#[test]
fn replace_range_preserves_annotations_and_merges_style_runs() {
    let mut paragraph = RichParagraph {
        text: "abcdef".to_string(),
        ..RichParagraph::default()
    };
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(0, 2),
        style: bold_style(),
    });
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(2, 4),
        style: italic_style(),
    });
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(4, 6),
        style: bold_style(),
    });
    paragraph.spans.push(RichSpan {
        range: text_range(0, 6),
        kind: InlineScopeKind::Link {
            id: Some("entry".to_string()),
            target: "https://example.com".to_string(),
        },
        order: 3,
    });

    paragraph.replace_range(text_range(2, 4), "");
    assert_eq!(paragraph.text, "abef");
    assert_eq!(paragraph.style_runs.len(), 1);
    assert_eq!(paragraph.style_runs[0].range, text_range(0, 4));
    assert_eq!(paragraph.style_runs[0].style, bold_style());
    assert_eq!(paragraph.spans.len(), 1);
    assert_eq!(paragraph.spans[0].range, text_range(0, 4));
    assert_eq!(paragraph.spans[0].order, 3);

    paragraph.replace_range(text_range(1, 3), "");
    assert_eq!(paragraph.text, "af");
    assert_eq!(paragraph.spans.len(), 1);
    assert_eq!(paragraph.spans[0].range, text_range(0, 2));

    paragraph.replace_range(text_range(0, 2), "");
    assert_eq!(paragraph.text, "");
    assert!(paragraph.style_runs.is_empty());
    assert!(paragraph.spans.is_empty());
}

#[test]
fn split_and_append_preserve_paragraph_style_and_merge_halves() {
    let mut paragraph = RichParagraph {
        text: "ab图cd".to_string(),
        paragraph_style: huozi::parser::ParagraphStyleOverride {
            indent: Some(FirstLineIndent::Fixed(1.0)),
            ..Default::default()
        },
        ..RichParagraph::default()
    };
    paragraph.style_runs.push(RichStyleRun {
        range: text_range(0, 5),
        style: bold_style(),
    });
    paragraph.spans.push(RichSpan {
        range: text_range(0, 5),
        kind: InlineScopeKind::Underline(LineStyle::default()),
        order: 9,
    });
    paragraph.objects.push(object(text_range(2, 3), "icon"));

    let mut right = paragraph.split_at(ScalarOffset::new(1));
    assert_eq!(paragraph.text, "a");
    assert_eq!(right.text, "b图cd");
    assert_eq!(
        paragraph.paragraph_style.indent,
        Some(FirstLineIndent::Fixed(1.0))
    );
    assert_eq!(
        right.paragraph_style.indent,
        Some(FirstLineIndent::Fixed(1.0))
    );
    assert_eq!(paragraph.style_runs[0].range, text_range(0, 1));
    assert_eq!(right.style_runs[0].range, text_range(0, 4));
    assert_eq!(paragraph.spans[0].range, text_range(0, 1));
    assert_eq!(right.spans[0].range, text_range(0, 4));
    assert!(paragraph.objects.is_empty());
    assert_eq!(right.objects.len(), 1);
    assert_eq!(right.objects[0].range, text_range(1, 2));

    right.paragraph_style.indent = Some(FirstLineIndent::Fixed(3.0));
    assert_eq!(
        right.paragraph_style.indent,
        Some(FirstLineIndent::Fixed(3.0))
    );
    paragraph.append(right);
    assert_eq!(paragraph.text, "ab图cd");
    assert_eq!(
        paragraph.paragraph_style.indent,
        Some(FirstLineIndent::Fixed(1.0))
    );
    assert_eq!(paragraph.style_runs.len(), 1);
    assert_eq!(paragraph.style_runs[0].range, text_range(0, 5));
    assert_eq!(paragraph.style_runs[0].style, bold_style());
    assert_eq!(paragraph.spans.len(), 1);
    assert_eq!(paragraph.spans[0].range, text_range(0, 5));
    assert_eq!(paragraph.spans[0].order, 9);
    assert_eq!(paragraph.objects.len(), 1);
    assert_eq!(paragraph.objects[0].range, text_range(2, 3));
}

#[test]
fn split_at_moves_out_of_inline_object_and_empty_paragraph_insert_uses_base_style() {
    let mut paragraph = RichParagraph {
        text: "a图标b".to_string(),
        ..RichParagraph::default()
    };
    paragraph.objects.push(object(text_range(1, 3), "icon"));
    let right = paragraph.split_at(ScalarOffset::new(2));
    assert_eq!(paragraph.text, "a图标");
    assert_eq!(right.text, "b");
    assert_eq!(paragraph.objects.len(), 1);
    assert_eq!(paragraph.objects[0].range, text_range(1, 3));
    assert!(right.objects.is_empty());

    let mut empty = RichParagraph::default();
    let inserted = empty.replace_range(text_range(0, 0), "新文本");
    assert_eq!(text_range(0, 3), inserted);
    assert_eq!(empty.text, "新文本");
    assert!(empty.style_runs.is_empty());
    assert!(empty.spans.is_empty());
    assert!(empty.objects.is_empty());
}
