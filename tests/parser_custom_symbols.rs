use huozi::parser::{Element, Segment, parse_with};

#[test]
fn custom_symbols_preserve_attributes_and_nesting() {
    let elements = parse_with::<'【', '】'>(&Segment::dummy(
        "文本 【span size=24】【ruby text='nèi'】内【/ruby】【/span】",
    ))
    .unwrap();
    let Element::Block {
        tag,
        attributes,
        inner,
        ..
    } = &elements[1]
    else {
        panic!("expected span block");
    };
    assert_eq!(tag, "span");
    assert_eq!(attributes[0].name, "size");
    let Element::Block {
        tag, attributes, ..
    } = &inner[0]
    else {
        panic!("expected ruby block");
    };
    assert_eq!(tag, "ruby");
    assert_eq!(attributes[0].value, "nèi");
}

#[test]
fn only_br_marker_values_accept_escaped_line_breaks() {
    let elements = parse_with::<'【', '】'>(&Segment::dummy(
        r#"【br inlineEllipsis="中\n文" blockEllipsis='…\r\nMore' /】"#,
    ))
    .unwrap();
    let Element::SelfClosing { attributes, .. } = &elements[0] else {
        panic!("expected br");
    };
    assert_eq!("中\n文", attributes[0].value);
    assert_eq!("…\r\nMore", attributes[1].value);
    for source in [
        r#"【br align="a\nb" /】"#,
        r#"【span inlineEllipsis="a\nb" /】"#,
    ] {
        let elements = parse_with::<'【', '】'>(&Segment::dummy(source)).unwrap();
        assert!(matches!(&elements[0], Element::Text { content, .. } if content == source));
    }
}

#[test]
fn custom_symbols_keep_escaped_text() {
    let elements = parse_with::<'【', '】'>(&Segment::dummy("【【标签】】")).unwrap();
    assert!(matches!(&elements[0], Element::Text { content, .. } if content == "【标签】"));
}
