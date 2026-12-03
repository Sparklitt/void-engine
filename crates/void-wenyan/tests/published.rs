//! Wenyan programs from the language's published examples (`examples/` of github.com/wenyan-lang/wenyan), each
//! with the bytes `@wenyan/cli` 0.3.4 prints for it (`samples/<name>.out`). Then the refusals and the port's
//! conformance suite.

use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};
use void_wenyan::Wenyan;

fn run(program: &str) -> Result<String, RunError> {
    Wenyan
        .run(program.as_bytes(), b"", Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn kind(program: &str) -> Option<&'static str> {
    match run(program) {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

macro_rules! published {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_str!(concat!("samples/", $name, ".wy"));
            let expected = include_str!(concat!("samples/", $name, ".out"));
            assert_eq!(run(program).unwrap(), expected);
        }
    )*};
}

published! {
    hello_world: "helloworld",
    hello_world_three_times: "helloworld+",
    factorial: "factorial",
    fizzbuzz: "fizzbuzz",
    euclidean: "euclidean",
    collatz: "collatz",
    multiplication_table: "multiplication_table",
    fibonacci: "fibonacci",
}

#[test]
fn refuses_what_integers_cannot_hold() {
    assert_eq!(kind("除七以二。書之。"), Some("inexact-division"));
    assert_eq!(kind("除七以零。書之。"), Some("division-by-zero"));
    assert_eq!(kind("除負七以二。所餘幾何。書之。"), Some("division-sign"));
    assert_eq!(kind("乘九百京以九百京。書之。"), Some("overflow"));
    assert_eq!(kind("吾有一數。曰一千京。書之。"), Some("numeral"));
}

#[test]
fn refuses_a_source_in_another_normalization() {
    // E19: 「豈」 (eight three-byte characters in) written with the compatibility ideograph U+F900 instead of U+8C48.
    let program = "吾有一言。曰「「\u{F900}」」。書之。";
    assert_eq!(
        run(program),
        Err(RunError::Program {
            kind: "not-nfc",
            at: Some(24)
        })
    );
}

#[test]
fn errors_name_the_statement() {
    assert_eq!(
        run("吾有一數。曰一。書之。夫「無」。書之。"),
        Err(RunError::Program {
            kind: "unknown-name",
            at: Some(33)
        })
    );
    assert_eq!(kind("吾有一數。曰一。名之曰「甲」。施「甲」。"), Some("not-a-function"));
    assert_eq!(
        kind("吾有一術。名之曰「自」。是術曰。施「自」。是謂「自」之術也。施「自」。"),
        Some("call-depth")
    );
    assert_eq!(kind("若陽者。書之。"), Some("unclosed-block"));
    assert_eq!(kind("曰"), Some("expected-statement"));
}

#[test]
fn conformance() {
    let programs = Programs {
        halts: (
            "吾有一言。曰「「問天地好在。」」。書之。".as_bytes(),
            b"",
            "問天地好在。\n".as_bytes(),
        ),
        loops: "恆為是。云云。".as_bytes(),
        floods: "恆為是。吾有一言。曰「「文」」。書之。云云。".as_bytes(),
    };
    assert_eq!(conformance::check(&Wenyan, programs), []);
}
