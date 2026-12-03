//! The svg and png targets pass the shared suite, lay text out at the locale's start edge, name the picture by the
//! page's title, and refuse a theme without their inks and a page past the largest side. That the two targets show
//! the same pixels is checked by the site that uses the engine, which decodes each PNG and compares it with its SVG.

use void_ir::{Id, MessageRef, Node};
use void_picture::constants::{PICTURE_ADVANCE, PICTURE_MAX_SIDE, PICTURE_PADDING, PICTURE_WIDTH};
use void_picture::{Png, Svg};
use void_target::conformance::{Example, check, example};
use void_target::{Fault, Target, TargetError};

/// The example's words, read here on their own so the expected sizes come from the fixture, not the target.
const WORDS: &str = include_str!("../../void-target/fixtures/words.json");
/// The void theme's `color-ink` (the void theme): the colour of a text's bars.
const VOID_INK: &str = "#ecebf5";

#[expect(clippy::expect_used, reason = "a test helper: a broken fixture should stop the test")]
fn the_example() -> Example {
    example().expect("the example reads")
}

fn id(s: &str) -> Id {
    Id::new(s).unwrap_or_else(|_| unreachable!("the tests pass valid ids"))
}

fn text(message: &str) -> Node {
    Node::Text(MessageRef {
        id: id(message),
        args: std::collections::BTreeMap::new(),
    })
}

/// The characters of `message` in `lang`, as the fixture spells it.
fn chars(lang: &str, message: &str) -> u64 {
    let words: serde_json::Value = serde_json::from_str(WORDS).unwrap_or_default();
    let n = words[lang][message].as_str().map_or(0, |s| s.chars().count());
    u64::try_from(n).unwrap_or_default()
}

/// The example with the home page's body replaced by `body`.
fn with_home(body: Vec<Node>) -> Example {
    let mut e = the_example();
    if let Some(home) = e.site.pages.get_mut(&id("home")) {
        home.body = body;
    }
    e
}

fn svg_of(files: &[void_target::File], path: &str) -> String {
    files
        .iter()
        .find(|f| f.path == path)
        .map(|f| String::from_utf8_lossy(&f.bytes).into_owned())
        .unwrap_or_default()
}

#[test]
fn both_targets_pass_the_suite() {
    let e = the_example();
    assert_eq!(check(&Svg, &e.input()), Ok(()));
    assert_eq!(check(&Png, &e.input()), Ok(()));
}

#[test]
fn each_page_is_drawn_in_every_locale_and_theme() {
    let e = the_example();
    let paths: Vec<String> = Png
        .render(&e.input())
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.path)
        .collect();
    let mut want = Vec::new();
    for lang in ["ar", "en"] {
        for theme in ["parchment", "void"] {
            for page in ["home", "missing"] {
                want.push(format!("{lang}/{theme}/{page}.png"));
            }
        }
    }
    assert_eq!(paths, want);
}

/// E143: a text's bars start at the locale's start edge: the left padding in English, the right in Arabic.
#[test]
fn text_starts_at_the_start_edge() {
    let e = with_home(vec![text("error-line")]);
    let files = Svg.render(&e.input()).unwrap_or_default();
    for (lang, rtl) in [("en", false), ("ar", true)] {
        let run = chars(lang, "error-line") * PICTURE_ADVANCE;
        assert!(run > 0 && run < PICTURE_WIDTH - 2 * PICTURE_PADDING);
        let x = if rtl {
            PICTURE_WIDTH - PICTURE_PADDING - run
        } else {
            PICTURE_PADDING
        };
        let svg = svg_of(&files, &format!("{lang}/void/home.svg"));
        let bar = format!("<path fill=\"{VOID_INK}\" d=\"M{x} {PICTURE_PADDING}h{run}v1h-{run}z");
        assert!(svg.contains(&bar), "{lang}: no {bar} in {svg}");
    }
}

/// E144: the picture's accessible name is the page's title, escaped as XML text.
#[test]
fn the_picture_is_named_by_the_title() {
    let mut e = the_example();
    if let Some(home) = e.site.pages.get_mut(&id("home")) {
        home.title = MessageRef {
            id: id("brag"),
            args: std::collections::BTreeMap::new(),
        };
    }
    let files = Svg.render(&e.input()).unwrap_or_default();
    let svg = svg_of(&files, "en/void/home.svg");
    assert!(
        svg.contains(" role=\"img\"><title>Built with &lt;24&gt; languages &amp; &quot;no&quot; regrets</title><path")
    );
}

/// E141: a theme without one of the inks (or with it as another kind of value) is refused, naming the theme.
#[test]
fn a_theme_without_an_ink_is_refused() {
    let mut e = the_example();
    if let Some(tokens) = e.themes.get_mut(&id("void")) {
        tokens.remove(&id("color-accent-2"));
    }
    let refused = Err(TargetError::Theme { theme: id("void") });
    assert_eq!(Svg.render(&e.input()), refused);
    assert_eq!(Png.render(&e.input()), refused);
}

/// E142: a page taller than `pictures.max_side` is refused, never cut or written huge.
#[test]
fn a_page_past_the_largest_side_is_refused() {
    let lines = usize::try_from(PICTURE_MAX_SIDE).unwrap_or_default();
    let e = with_home(vec![text("error-line"); lines]);
    let refused = Err(TargetError::Page {
        page: id("home"),
        fault: Fault::Size,
    });
    assert_eq!(Svg.render(&e.input()), refused);
    assert_eq!(Png.render(&e.input()), refused);
}
