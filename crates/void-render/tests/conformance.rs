//! The renderer writes the bytes Guile wrote (E14) for the IR example, and refuses each
//! kind of bad input. The golden pages in `tests/conformance/` come from Guile.

use serde_json::Value;
use void_ir::{Id, MessageRef};
use void_render::{Head, RenderError, Words, render};

const DIR: &str = "tests/conformance";
const SITE: &str = include_str!("conformance/site.sexpr");
const WORDS: &str = include_str!("conformance/words.sexpr");
const HEAD: &str = include_str!("conformance/head.sexpr");
const GOLDEN: &[(&str, &str)] = &[
    ("home", include_str!("conformance/home.html")),
    ("missing", include_str!("conformance/missing.html")),
];

/// The conformance words: a message is its id's text, its arguments unused (they are the build's business).
struct Table(Value);

impl Words for Table {
    fn lang(&self) -> &str {
        self.0["lang"].as_str().unwrap_or_default()
    }
    fn text(&self, message: &MessageRef) -> Option<String> {
        self.0["messages"][message.id.as_str()].as_str().map(str::to_owned)
    }
}

#[expect(clippy::expect_used, reason = "a test helper: a broken fixture should stop the test")]
fn head() -> Head {
    let value = void_sexpr::from_sexpr(HEAD).expect("the head reads");
    serde_json::from_value(value).expect("the head is a Head")
}

#[expect(clippy::expect_used, reason = "a test helper: a broken fixture should stop the test")]
fn words() -> Table {
    Table(void_sexpr::from_sexpr(WORDS).expect("the words read"))
}

#[expect(clippy::expect_used, reason = "a test helper: the tests pass valid ids")]
fn id(s: &str) -> Id {
    Id::new(s).expect("an id")
}

#[test]
fn the_site_sexpr_is_the_ir_example() {
    let json: Value = serde_json::from_str(include_str!("../../void-ir/tests/fixtures/site.json")).expect("JSON");
    assert_eq!(
        void_sexpr::to_sexpr(&json).as_deref(),
        Ok(SITE),
        "{DIR}/site.sexpr is stale"
    );
}

#[test]
fn each_page_is_the_bytes_guile_wrote() {
    for (page, golden) in GOLDEN {
        let html = render(SITE, &id(page), &words(), &head()).expect("the page renders");
        let first = html.bytes().zip(golden.bytes()).position(|(a, b)| a != b);
        assert!(
            html == *golden,
            "{DIR}/{page}.html differs at byte {:?}",
            first.unwrap_or(html.len().min(golden.len()))
        );
    }
}

#[test]
fn bad_input_is_refused_by_kind() {
    let w = words();
    assert_eq!(render(SITE, &id("nowhere"), &w, &head()), Err(RenderError::UnknownPage));
    assert_eq!(render("(obj)", &id("home"), &w, &head()), Err(RenderError::Shape));
    assert_eq!(render(SITE, &id("parts"), &w, &head()), Err(RenderError::Slot));
    assert!(matches!(
        render("(obj", &id("home"), &w, &head()),
        Err(RenderError::Read(_))
    ));
    let no_route = SITE.replace(r#" (obj ("page" "missing") ("path" "/not-found/"))"#, "");
    assert_ne!(no_route, SITE);
    assert_eq!(
        render(&no_route, &id("home"), &w, &head()),
        Err(RenderError::UnknownRoute)
    );
    let short = Table(serde_json::json!({"lang": "en", "messages": {"site-name": "x"}}));
    assert_eq!(
        render(SITE, &id("home"), &short, &head()),
        Err(RenderError::UnknownMessage)
    );
}

/// A link's path is the route's under `/<tag>` in every locale but the source.
#[test]
fn a_link_goes_to_the_route_in_the_page_locale() {
    let mut other = head();
    other.locales = vec!["ja".to_owned(), "en".to_owned()];
    for (head, want) in [(head(), "href=\"/\""), (other, "href=\"/en/\"")] {
        let html = render(SITE, &id("missing"), &words(), &head).expect("the page renders");
        assert!(
            html.contains(&format!("<a class=\"home\" {want} data-glitch=\"true\">")),
            "{html}"
        );
    }
}

/// E129: every element says its contract's role, as `role` only where the element does not already mean it (WAI-ARIA
/// in HTML: `form`, `button`, `input type=text`, `ul`, `li` and `a href` carry their own).
#[test]
fn each_element_says_its_role() {
    let html = render(SITE, &id("home"), &words(), &head()).expect("the page renders");
    assert!(html.contains("<div class=\"hero\" role=\"banner\""), "{html}");
    for tag in ["form", "button", "input", "ul", "li", "a"] {
        let opened: Vec<&str> = html.split(&format!("<{tag} ")).skip(1).collect();
        assert!(!opened.is_empty(), "the example has a {tag}");
        for rest in opened {
            let attrs = rest.split('>').next().unwrap_or_default();
            assert!(!attrs.contains("role="), "<{tag} {attrs}>");
        }
    }
}

/// E131: WAI-ARIA 1.2 requires `aria-level` on the heading role; a `div` heading carries its contract's level.
#[test]
fn a_heading_says_its_level() {
    let html = render(SITE, &id("missing"), &words(), &head()).expect("the page renders");
    assert!(
        html.contains("<div class=\"headline\" role=\"heading\" aria-level=\"1\">"),
        "{html}"
    );
}

/// E127: without the runtime a form still posts to its endpoint, a link still goes, and nothing starts hidden.
#[test]
fn the_page_works_without_the_runtime() {
    let html = render(SITE, &id("home"), &words(), &head()).expect("the page renders");
    assert!(html.contains("<form class=\"signup\" action=\"/api/join\" method=\"post\""));
    assert!(html.contains("<a class=\"home\" href=\"/\""));
    assert!(!html.contains(" hidden"));
}

/// The example site with `key` of the object at `path` taken out, or set to `put`, as the renderer reads it.
#[expect(clippy::expect_used, reason = "a test helper: a broken fixture should stop the test")]
fn changed(path: &str, key: &str, put: Option<Value>) -> String {
    let mut v: Value = serde_json::from_str(include_str!("../../void-ir/tests/fixtures/site.json")).expect("JSON");
    let at = v
        .pointer_mut(path)
        .and_then(Value::as_object_mut)
        .expect("an object in the example");
    match put {
        Some(put) => at.insert(key.to_owned(), put),
        None => at.remove(key),
    };
    void_sexpr::to_sexpr(&v).expect("S-expressions")
}

/// What the build's checks refuse first is refused here too, by kind (E101, E122, E124, E128).
#[test]
fn bad_behaviour_is_refused_by_kind() {
    let (w, h, home) = (words(), head(), id("home"));
    let field = "/pages/home/body/2/component/children/0/component";
    let cases = [
        (changed("/contracts", "send", None), RenderError::NoContract),
        (changed("/config/endpoints", "join", None), RenderError::UnknownEndpoint),
        (changed(field, "ref", None), RenderError::Unnamed),
        (
            changed(
                field,
                "children",
                Some(serde_json::json!([{"text": {"id": "send-label"}}])),
            ),
            RenderError::Childless,
        ),
    ];
    for (site, want) in cases {
        assert_eq!(render(&site, &home, &w, &h), Err(want));
    }
    let mut marked = words();
    marked.0["messages"]["site-name"] = Value::from("VOID\u{E000}name\u{E001}");
    assert_eq!(render(SITE, &home, &marked, &h), Err(RenderError::Field));
}
