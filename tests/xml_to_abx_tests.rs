#![cfg(feature = "xml")]

use android_abx::{
    AbxError, AbxParser, Attribute, AttributeValue, Event, Limit, XmlToAbxLimits,
    xml_to_abx_with_limits,
};

#[test]
fn xml_to_abx_encodes_self_closing_tag() {
    let bytes = android_abx::xml_to_abx("<a/>").unwrap();
    let events = AbxParser::new(&bytes).unwrap().collect_events().unwrap();
    assert_eq!(
        events,
        vec![
            Event::StartDocument,
            Event::StartTag {
                name: "a".into(),
                attributes: vec![]
            },
            Event::EndTag { name: "a".into() },
            Event::EndDocument,
        ]
    );
}

fn attr<'a>(attributes: &'a [Attribute], name: &str) -> &'a AttributeValue {
    &attributes.iter().find(|a| a.name == name).unwrap().value
}

#[test]
fn xml_to_abx_encodes_cdata_comment_pi_doctype() {
    let xml =
        "<!DOCTYPE root><root><!--a comment--><![CDATA[raw <not-a-tag>]]><?pi target data?></root>";
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let events = AbxParser::new(&bytes).unwrap().collect_events().unwrap();
    assert_eq!(
        events,
        vec![
            Event::StartDocument,
            Event::DocDecl("root".into()),
            Event::StartTag {
                name: "root".into(),
                attributes: vec![]
            },
            Event::Comment("a comment".into()),
            Event::CdataSection("raw <not-a-tag>".into()),
            Event::ProcessingInstruction("pi target data".into()),
            Event::EndTag {
                name: "root".into()
            },
            Event::EndDocument,
        ]
    );
}

#[test]
fn xml_to_abx_passes_namespace_prefixed_names_through_opaquely() {
    let xml = r#"<ns:root xmlns:ns="urn:example" ns:attr="v"></ns:root>"#;
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let events = AbxParser::new(&bytes).unwrap().collect_events().unwrap();
    match &events[1] {
        Event::StartTag { name, attributes } => {
            assert_eq!(name, "ns:root");
            assert_eq!(*attr(attributes, "xmlns:ns"), s("urn:example"));
            assert_eq!(*attr(attributes, "ns:attr"), s("v"));
        }
        other => panic!("expected StartTag, got {other:?}"),
    }
    assert_eq!(
        events[2],
        Event::EndTag {
            name: "ns:root".into()
        }
    );
}

#[test]
fn xml_to_abx_preserves_whitespace_only_text_literally() {
    let xml = "<root>\n  <a/>\n  <b/>\n</root>";
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let events = AbxParser::new(&bytes).unwrap().collect_events().unwrap();
    assert_eq!(
        events,
        vec![
            Event::StartDocument,
            Event::StartTag {
                name: "root".into(),
                attributes: vec![]
            },
            Event::Text("\n  ".into()),
            Event::StartTag {
                name: "a".into(),
                attributes: vec![]
            },
            Event::EndTag { name: "a".into() },
            Event::Text("\n  ".into()),
            Event::StartTag {
                name: "b".into(),
                attributes: vec![]
            },
            Event::EndTag { name: "b".into() },
            Event::Text("\n".into()),
            Event::EndTag {
                name: "root".into()
            },
            Event::EndDocument,
        ]
    );
}

fn s(v: &str) -> AttributeValue {
    AttributeValue::String(v.to_string())
}

#[test]
fn simple_pkg_fixture_round_trips() {
    let xml = include_str!("fixtures/simple_pkg.xml");
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let attrs = AbxParser::new(&bytes)
        .unwrap()
        .attributes_of("pkg")
        .unwrap()
        .unwrap();
    assert_eq!(*attr(&attrs, "name"), s("com.example.chat"));
    assert_eq!(*attr(&attrs, "version"), s("3"));
    assert_eq!(*attr(&attrs, "flags"), s("1"));
}

#[test]
fn nested_permissions_fixture_round_trips() {
    let xml = include_str!("fixtures/nested_permissions.xml");
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let events = AbxParser::new(&bytes).unwrap().collect_events().unwrap();

    let pkg_name = events.iter().find_map(|e| match e {
        Event::StartTag { name, attributes } if name == "pkg" => {
            attr(attributes, "name").as_string()
        }
        _ => None,
    });
    assert_eq!(pkg_name, Some("com.example.chat"));

    let permission_names: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            Event::StartTag { name, attributes } if name == "permission" => {
                attr(attributes, "name").as_string()
            }
            _ => None,
        })
        .collect();
    assert_eq!(permission_names, vec!["INTERNET", "CAMERA"]);

    let description_start = events
        .iter()
        .position(|e| matches!(e, Event::StartTag { name, .. } if name == "description"))
        .unwrap();
    assert_eq!(
        events[description_start + 1],
        Event::Text("A chat app".into())
    );
}

#[test]
fn booleans_fixture_stays_string_typed() {
    // No type inference, unlike xml2abx.
    let xml = include_str!("fixtures/booleans.xml");
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let attrs = AbxParser::new(&bytes)
        .unwrap()
        .attributes_of("settings")
        .unwrap()
        .unwrap();
    assert_eq!(*attr(&attrs, "enabled"), s("true"));
    assert_eq!(*attr(&attrs, "hidden"), s("false"));
    assert_eq!(*attr(&attrs, "count"), s("12345"));
    assert_eq!(*attr(&attrs, "ratio"), s("3.14"));
}

#[test]
fn repeated_strings_fixture_round_trips() {
    let xml = include_str!("fixtures/repeated_strings.xml");
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let events = AbxParser::new(&bytes).unwrap().collect_events().unwrap();

    let items: Vec<(&str, &str, &str)> = events
        .iter()
        .filter_map(|e| match e {
            Event::StartTag { name, attributes } if name == "item" => Some((
                attr(attributes, "id").as_string()?,
                attr(attributes, "category").as_string()?,
                attr(attributes, "name").as_string()?,
            )),
            _ => None,
        })
        .collect();

    assert_eq!(
        items,
        vec![
            ("1", "tools", "Hammer"),
            ("2", "tools", "Wrench"),
            ("3", "tools", "Screwdriver"),
            ("4", "parts", "Bolt"),
            ("5", "parts", "Nut"),
            ("6", "parts", "Washer"),
            ("7", "tools", "Pliers"),
        ]
    );
}

#[test]
fn special_chars_fixture_decodes_entities_consistently() {
    let xml = include_str!("fixtures/special_chars.xml");
    let bytes = android_abx::xml_to_abx(xml).unwrap();
    let mut p = AbxParser::new(&bytes).unwrap();
    let attrs = p.attributes_of("note").unwrap().unwrap();
    assert_eq!(*attr(&attrs, "title"), s("Tom & Jerry <3>"));

    let full_xml = android_abx::xml_to_abx(xml)
        .and_then(|b| android_abx::abx_to_xml(&b))
        .unwrap();
    assert!(full_xml.contains(r#"title="Tom &amp; Jerry &lt;3&gt;""#));
    assert!(full_xml.contains(r#">Use &quot;quotes&quot; &amp; &apos;apostrophes&apos; safely<"#));
}

macro_rules! golden {
    ($($name:literal: $xml:literal),* $(,)?) => {
        [$((
            $name,
            include_str!(concat!("fixtures/", $xml)),
            include_bytes!(concat!("fixtures/xml_to_abx_0_4_0/", $name, ".abx")).as_slice(),
        )),*]
    };
}

// ABX bytes written by android-abx 0.4.0.
const GOLDEN: [(&str, &str, &[u8]); 6] = golden![
    "booleans": "booleans.xml",
    "nested_permissions": "nested_permissions.xml",
    "repeated_strings": "repeated_strings.xml",
    "simple_pkg": "simple_pkg.xml",
    "special_chars": "special_chars.xml",
    "mixed": "xml_to_abx_0_4_0/mixed.xml",
];

#[test]
fn output_is_identical_to_0_4_0() {
    for (name, xml, expected) in GOLDEN {
        assert_eq!(android_abx::xml_to_abx(xml).unwrap(), expected, "{name}");
        let mut out = Vec::new();
        android_abx::xml_to_abx_into(xml, &mut out).unwrap();
        assert_eq!(out, expected, "{name}");
        let out = xml_to_abx_with_limits(xml, Vec::new(), &XmlToAbxLimits::default()).unwrap();
        assert_eq!(out, expected, "{name}");
    }
}

#[track_caller]
fn assert_limit(xml: &str, at_max: XmlToAbxLimits, below: XmlToAbxLimits, expected: (Limit, u64)) {
    let full = android_abx::xml_to_abx(xml).unwrap();
    assert_eq!(
        xml_to_abx_with_limits(xml, Vec::new(), &at_max).unwrap(),
        full
    );

    let mut out = Vec::new();
    match xml_to_abx_with_limits(xml, &mut out, &below) {
        Err(AbxError::LimitExceeded { limit, max }) => assert_eq!((limit, max), expected),
        other => panic!("expected LimitExceeded, got {other:?}"),
    }
    assert!(out.len() < full.len());
    assert!(full.starts_with(&out));
}

fn unlimited() -> XmlToAbxLimits {
    XmlToAbxLimits::default()
}

#[test]
fn limit_elements() {
    assert_limit(
        "<r><a/><b></b><c/></r>",
        unlimited().max_elements(4),
        unlimited().max_elements(3),
        (Limit::Elements, 3),
    );
}

#[test]
fn limit_attributes_is_per_element() {
    assert_limit(
        r#"<r a="1" b="2"><x a="1" b="2" c="3"/><y a="1"/></r>"#,
        unlimited().max_attributes_per_element(3),
        unlimited().max_attributes_per_element(2),
        (Limit::AttributesPerElement, 2),
    );
}

#[test]
fn limit_attributes_writes_nothing_past_the_maximum() {
    let mut out = Vec::new();
    let limits = unlimited().max_attributes_per_element(2);
    xml_to_abx_with_limits(r#"<r a="1" b="2" c="3"/>"#, &mut out, &limits).unwrap_err();
    let mut parser = AbxParser::new(&out).unwrap();
    parser.next_event().unwrap();
    match parser.next_event().unwrap().unwrap() {
        Event::StartTag { attributes, .. } => assert_eq!(attributes.len(), 2),
        other => panic!("expected StartTag, got {other:?}"),
    }
}

#[test]
fn limit_depth_counts_start_and_empty_tags_and_resets_on_close() {
    for xml in [
        "<r><a><b/></a><a><b/></a><c/></r>",
        "<r><a><b></b></a><a><b></b></a></r>",
    ] {
        assert_limit(
            xml,
            unlimited().max_depth(3),
            unlimited().max_depth(2),
            (Limit::Depth, 2),
        );
    }
}

#[test]
fn limit_name_bytes_covers_elements_and_attributes() {
    for xml in ["<r><abcd/></r>", r#"<r abcd="a long enough value"/>"#] {
        assert_limit(
            xml,
            unlimited().max_name_bytes(4),
            unlimited().max_name_bytes(3),
            (Limit::NameBytes, 3),
        );
    }
}

#[test]
fn limit_output_bytes_holds_at_every_size() {
    let (_, xml, full) = GOLDEN[5];
    let len = full.len() as u64;
    assert_limit(
        xml,
        unlimited().max_output_bytes(len),
        unlimited().max_output_bytes(len - 1),
        (Limit::OutputBytes, len - 1),
    );
    for max in 0..len {
        let mut out = Vec::new();
        let err =
            xml_to_abx_with_limits(xml, &mut out, &unlimited().max_output_bytes(max)).unwrap_err();
        assert!(
            matches!(err, AbxError::LimitExceeded { limit: Limit::OutputBytes, max: m } if m == max),
            "{max}: {err:?}"
        );
        assert!(out.len() as u64 <= max);
        assert!(full.starts_with(&out));
    }
}

#[test]
fn sink_error_is_reported_as_io() {
    struct Failing;
    impl std::io::Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("disk full"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let result = xml_to_abx_with_limits("<a/>", Failing, &unlimited().max_output_bytes(100));
    assert!(matches!(result, Err(AbxError::Io(_))));
}

#[test]
fn custom_entities_and_doctype_are_not_expanded() {
    let xml = r#"<!DOCTYPE r [<!ENTITY lol "expanded">]><r>&lol;</r>"#;
    let events = android_abx::abx_events(&android_abx::xml_to_abx(xml).unwrap()).unwrap();
    assert_eq!(
        events[1],
        Event::DocDecl(r#"r [<!ENTITY lol "expanded">]"#.into())
    );
    assert_eq!(events[3], Event::EntityReference("lol".into()));
}

#[test]
fn more_names_than_the_intern_pool_holds_round_trip() {
    const COUNT: usize = 0xFFFE + 100;
    let mut xml = String::from("<r>");
    for _ in 0..2 {
        for i in 0..COUNT {
            xml.push_str(&format!("<n{i}/>"));
        }
    }
    xml.push_str("</r>");

    let events = android_abx::abx_events(&android_abx::xml_to_abx(&xml).unwrap()).unwrap();
    let names = events[2..].iter().filter_map(|e| match e {
        Event::StartTag { name, .. } => Some(name.as_str()),
        _ => None,
    });
    let expected: Vec<String> = (0..COUNT).map(|i| format!("n{i}")).collect();
    assert!(names.eq(expected.iter().chain(&expected).map(String::as_str)));
}

#[test]
fn custom_entity_in_attribute_value_is_an_error() {
    let xml = r#"<!DOCTYPE r [<!ENTITY lol "expanded">]><r a="&lol;"/>"#;
    assert!(matches!(
        android_abx::xml_to_abx(xml),
        Err(AbxError::Xml(_))
    ));
}
