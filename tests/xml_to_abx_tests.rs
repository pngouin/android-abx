#![cfg(feature = "xml")]

use android_abx::{AbxParser, Attribute, AttributeValue, Event};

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
    }
}
