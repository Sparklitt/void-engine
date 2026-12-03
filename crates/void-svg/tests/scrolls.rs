//! SVG scrolls: drawings whose groups are components. The expected IR is written by hand from the
//! mapping in `src/lib.rs`; the refusals cover what XML allows and a scroll must not do (E45). Then the port's conformance suite.

use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};
use void_svg::Svg;

fn read(svg: &str) -> Result<String, RunError> {
    Svg.run(svg.as_bytes(), b"", Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn kind(svg: &str) -> Option<&'static str> {
    match read(svg) {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

const NS: &str = "http://www.w3.org/2000/svg";

const SCROLL: &str = r#"<?xml version="1.0"?>
<!-- a comment -->
<svg xmlns="http://www.w3.org/2000/svg" data-stage="scribe" data-component="formats" data-personality="plain">
  <rect width="10" height="10"/>
  <g data-kind="panel" data-prop-label="message:formats-title" data-prop-size="int:-3" data-prop-on="bool:true"
     data-prop-ratio="ratio:5/4" data-prop-to="route:home" data-prop-ink="token:color-ink" data-prop-mark="icon:star">
    <g transform="translate(1 2)"><text data-message="formats-svg" x="1">drawn words are dropped &amp; &#x263A;</text></g>
    <g data-kind="item"><![CDATA[ <ignored> ]]><text data-message="formats-qr"/></g>
  </g>
</svg>
"#;

#[test]
fn groups_become_components() {
    let want = concat!(
        r#"{"site":{"components":{"formats":{"plain":{"stage":"scribe","component":{"kind":"panel","props":{"#,
        r#""label":{"message":{"id":"formats-title"}},"size":{"int":-3},"on":{"bool":true},"ratio":{"ratio":"5/4"},"#,
        r#""to":{"route":"home"},"ink":{"token":"color-ink"},"mark":{"icon":"star"}},"children":["#,
        r#"{"text":{"id":"formats-svg"}},{"component":{"kind":"item","children":[{"text":{"id":"formats-qr"}}]}}]}}}}}}"#,
    );
    assert_eq!(read(SCROLL).unwrap(), want);
}

/// E45: a document type declaration (the door to entity expansion) and malformed XML are refused.
#[test]
fn what_is_no_scroll_is_refused() {
    let svg = |body: &str| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" data-stage="scribe" data-component="c" data-personality="plain">{body}</svg>"#
        )
    };
    let laughs = r#"<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol">]><svg/>"#;
    for (doc, want) in [
        (laughs.to_owned(), "doctype"),
        (svg("<g data-kind=\"a\">"), "mismatched"),
        (svg("<g data-kind=\"a\"></h>"), "mismatched"),
        (svg(""), "one-component"),
        (svg("<g data-kind=\"a\"/><g data-kind=\"b\"/>"), "one-component"),
        (svg("<text data-message=\"t\"/>"), "one-component"),
        (svg("<g data-kind=\"Bad\"/>"), "id"),
        (svg("<g data-kind=\"a\" data-prop-x=\"colour:red\"/>"), "prop"),
        (svg("<g data-kind=\"a\" data-prop-x=\"ratio:0/4\"/>"), "prop"),
        (svg("<g data-kind=\"a\" a=\"1\" a=\"2\"/>"), "repeated-attribute"),
        (svg("<g data-kind=\"a\" t=\"&bogus;\"/>"), "entity"),
        ("<html/>".to_owned(), "root"),
        (
            r#"<svg data-stage="scribe" data-component="c" data-personality="plain"><g/></svg>"#.to_owned(),
            "root",
        ),
        (
            format!(r#"<svg xmlns="{NS}" data-component="c" data-personality="plain"><g data-kind="a"/></svg>"#),
            "id",
        ),
        (
            format!(r#"<svg xmlns="{NS}" data-stage="scribe" data-personality="plain"><g data-kind="a"/></svg>"#),
            "id",
        ),
        (format!("{}{}", "<g>".repeat(200), "</g>".repeat(200)), "depth"),
    ] {
        assert_eq!(kind(&doc), Some(want), "{doc}");
    }
}

#[test]
fn the_port_holds() {
    // A reader always halts: "looping" is a scroll with more elements than the small budget's steps, "flooding"
    // one printing more than its bytes.
    let many = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" data-stage="scribe" data-component="c" data-personality="plain"><g data-kind="a">{}</g></svg>"#,
        "<rect/>".repeat(20_000)
    );
    let failures = conformance::check(
        &Svg,
        Programs {
            halts: (
                br#"<svg xmlns="http://www.w3.org/2000/svg" data-stage="scribe" data-component="c" data-personality="plain"><g data-kind="a"/></svg>"#,
                b"",
                br#"{"site":{"components":{"c":{"plain":{"stage":"scribe","component":{"kind":"a","children":[]}}}}}}"#,
            ),
            loops: many.as_bytes(),
            floods: SCROLL.as_bytes(),
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
