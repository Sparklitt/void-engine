//! The examples of the Emojicode 1.0 beta 2 documentation (emojicode.org/docs: compile-and-run, literals,
//! variables, control flow), with the output the documentation gives for them; then what this subset refuses
//! (E71), the source's normalization (E19), and the port's conformance suite.

use void_emojicode::Emojicode;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str) -> Result<String, RunError> {
    Emojicode
        .run(program.as_bytes(), b"", Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn refused(program: &str) -> Option<(&'static str, Option<usize>)> {
    match run(program) {
        Err(RunError::Program { kind, at }) => Some((kind, at)),
        _ => None,
    }
}

/// `lines` inside the 🏁 block.
fn start(lines: &str) -> String {
    format!("🏁 🍇\n{lines}\n🍉\n")
}

#[test]
fn compile_and_run() {
    // The guide's first program; each 😀 prints its string and a line feed (the suite's hello.txt).
    assert_eq!(run("🏁 🍇\n  😀 🔤Hey!🔤❗\n🍉\n").unwrap(), "Hey!\n");
    // No space is needed between tokens, and ❗ may carry its variation selector.
    assert_eq!(run("🏁🍇😀🔤Hey!🔤❗\u{FE0F}🍉").unwrap(), "Hey!\n");
}

#[test]
fn literals() {
    // The escapes the literals page lists; ❌n is a line feed.
    assert_eq!(
        run(&start("😀 🔤a❌❌b❌🔤c❌🧲d❌te❌nf🔤❗")).unwrap(),
        "a❌b🔤c🧲d\te\nf\n"
    );
    // Interpolation of a string (the s package's string test) and of an integer.
    let program = start("🔤34🔤 ➡ s34\n31 ➡ daysInDecember\n😀 🔤12🧲s34🧲 🧲daysInDecember🧲🔤❗");
    assert_eq!(run(&program).unwrap(), "1234 31\n");
}

#[test]
fn variables() {
    // The variables page: a frozen binding, a mutable one declared and rebound.
    let program = start(
        "🔤Earth🔤 ➡ thirdPlanet\n🔤Tom🔤 ➡ 🖍🆕 catName\n🔤Kitty🔤 ➡ 🖍 catName\n😀 🔤🧲thirdPlanet🧲 🧲catName🧲🔤❗",
    );
    assert_eq!(run(&program).unwrap(), "Earth Kitty\n");
}

#[test]
fn comments() {
    let program = start(
        "💭 This comment ends at the end of the line. Exactly here\n💭🔜 This is a multiline comment. You can even make\nline breaks. 🔚💭\n😀 🔤after🔤❗",
    );
    assert_eq!(run(&program).unwrap(), "after\n");
}

#[test]
fn control_flow() {
    // The control flow page's 🔂 example: it prints tree, bee, lee and me.
    let program = start("🍿🔤tree🔤 🔤bee🔤 🔤lee🔤 🔤me🔤🍆 ➡ list\n\n🔂 name list 🍇\n  😀 name❗\n🍉");
    assert_eq!(run(&program).unwrap(), "tree\nbee\nlee\nme\n");
    // 🔁 runs while its condition holds: once here, then a rebinding stops it.
    let program = start("👍 ➡ 🖍🆕 again\n🔁 again 🍇\n  😀 🔤once🔤❗\n  👎 ➡ 🖍 again\n🍉");
    assert_eq!(run(&program).unwrap(), "once\n");
}

/// E71: what this subset leaves out, and what the compiler refuses, is refused before anything runs.
#[test]
fn what_the_subset_refuses() {
    let s = "🏁 🍇\n".len();
    for (lines, want) in [
        // ↪ (if), operators, methods other than 😀: not in the subset.
        ("↪ 👍 🍇 🍉", ("unsupported", Some(s))),
        ("1 ➕ 2 ➡ three", ("unsupported", Some(s + 2))),
        // Types the compiler checks, even in a statement never reached.
        ("🔁 👎 🍇 😀 1❗ 🍉", ("type", Some(s + "🔁 👎 🍇 ".len()))),
        ("🔁 1 🍇 🍉", ("type", Some(s))),
        ("🔂 x 1 🍇 🍉", ("type", Some(s))),
        ("🍿 1 🔤a🔤 🍆 ➡ mixed", ("type", Some(s + "🍿 1 ".len()))),
        ("🍿🍆 ➡ empty", ("empty-list", Some(s))),
        ("👍 ➡ b\n😀 🔤🧲b🧲🔤❗", ("type", Some(s + "👍 ➡ b\n😀 🔤🧲".len()))),
        ("1 ➡ n\n2 ➡ 🖍 n", ("frozen", Some(s + "1 ➡ n\n".len()))),
        ("1 ➡ 🖍🆕 n\n🔤a🔤 ➡ 🖍 n", ("type", Some(s + "1 ➡ 🖍🆕 n\n".len()))),
        ("2 ➡ 🖍 n", ("undeclared", Some(s))),
        ("😀 x❗", ("undeclared", Some(s + "😀 ".len()))),
        ("1 ➡ n\n2 ➡ n", ("redeclared", Some(s + "1 ➡ n\n".len()))),
        ("😀 🔤a🔤", ("expected-bang", Some(s + "😀 🔤a🔤\n".len()))),
        ("😀 🔤a❌q🔤❗", ("escape", Some(s + "😀 🔤a".len()))),
        ("😀 🔤a🧲🔤b🔤🧲🔤❗", ("interpolation", Some(s + "😀 🔤a".len()))),
        ("😀 🔤a❗", ("unclosed-string", Some(s + "😀 ".len()))),
        ("99999999999999999999 ➡ n", ("overflow", Some(s))),
    ] {
        assert_eq!(refused(&start(lines)), Some(want), "{lines}");
    }
    assert_eq!(refused("😀 🔤a🔤❗"), Some(("no-start", Some(0))));
    assert_eq!(
        refused("🏁 🍇 🍉 🏁 🍇 🍉"),
        Some(("unsupported", Some("🏁 🍇 🍉 ".len())))
    );
    assert_eq!(
        refused("🏁 🍇 💭🔜 open"),
        Some(("unclosed-comment", Some("🏁 🍇 ".len())))
    );
    assert_eq!(refused("🏁 🍇"), Some(("unclosed-block", Some("🏁 🍇".len()))));
}

/// E19: a source saved in another normalization (a combining accent after `e`) is refused at the mark.
#[test]
fn a_source_in_another_normalization_is_refused() {
    let program = start("😀 🔤cafe\u{301}🔤❗");
    let at = program.find('\u{301}');
    assert_eq!(refused(&program), Some(("not-nfc", at)));
}

#[test]
fn port_conformance() {
    let failed = conformance::check(
        &Emojicode,
        Programs {
            halts: ("🏁 🍇 😀 🔤Hey!🔤❗ 🍉".as_bytes(), b"", b"Hey!\n"),
            loops: "🏁 🍇 🔁 👍 🍇 🍉 🍉".as_bytes(),
            floods: "🏁 🍇 🔁 👍 🍇 😀 🔤void🔤❗ 🍉 🍉".as_bytes(),
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
}
