//! Our own LOLCODE programs (`tests/programs/`), one per area of the language, with the output lci 0.11.2 (the
//! reference, nixpkgs `lolcode`) prints for each: the expected bytes come from lci, never from this crate. Then the
//! errors lci's own suite expects, what this interpreter refuses where lci's behaviour is undefined or surprising
//! (E60), and the port's conformance suite.

use void_lolcode::Lolcode;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str, input: &str) -> Result<String, RunError> {
    Lolcode
        .run(program.as_bytes(), input.as_bytes(), Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn kind(program: &str) -> Option<&'static str> {
    match run(program, "") {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

/// `lines` between `HAI 1.3` and `KTHXBYE`.
fn main(lines: &str) -> String {
    format!("HAI 1.3\n{lines}\nKTHXBYE\n")
}

macro_rules! reference {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_str!(concat!("programs/", $name, ".lol"));
            let output = include_str!(concat!("programs/", $name, ".out"));
            assert_eq!(run(program, "").unwrap(), output);
        }
    )*};
}

reference! {
    structure: "structure",
    types: "types",
    operators: "operators",
    control: "control",
    functions: "functions",
}

/// `GIMMEH` reads to a newline, a carriage return or a NUL; what it read is expanded when printed, as any YARN.
#[test]
fn input() {
    let program = include_str!("programs/input.lol");
    let input = "cat:)\r\nsecond line\nthird";
    let output = include_str!("programs/input.out");
    assert_eq!(run(program, input).unwrap(), output);
}

/// The failures lci's own suite expects (`ERROR` in its `CMakeLists.txt`), in programs of our own; each comment names
/// the test directory of lci's suite it stands for.
#[test]
fn what_lci_refuses_is_refused() {
    for (program, want) in [
        // 1-Structure/2-MustBeginWithHAI
        ("VISIBLE 1\nKTHXBYE\n".to_owned(), "parse"),
        // 1-Structure/4-MustEndWithKTHXBYE
        ("HAI 1.3\nVISIBLE 1\n".to_owned(), "parse"),
        // 1-Structure/14-NoNewlineAfterJoinLF
        (main("VISIBLE 1 ...\n\nVISIBLE 2"), "empty-continuation"),
        // 2-Comments/2-MultipleLine/5-MustEndOnOwnLine
        (main("OBTW x TLDR VISIBLE 1"), "comment-end"),
        // 3-Types/1-Nil/4-NilToString
        (main("I HAS A n\nVISIBLE n"), "noob-cast"),
        // 4-Output/2-Booleans
        (main("VISIBLE WIN"), "troof-yarn"),
        // 6-Variables/1-MustDeclare
        (main("x R 1"), "undeclared"),
        // 6-Variables/2-NoRedefinition
        (main("I HAS A x\nI HAS A x"), "redeclared"),
        // 7-Operators/4-Division/12-IntegerDivisionBy0
        (main("VISIBLE QUOSHUNT OF 1 AN 0"), "division-by-zero"),
        // 7-Operators/17-ExplicitCast/3-ToInteger/5-FromString/3-NonNumber
        (main("VISIBLE MAEK \"abc\" A NUMBR"), "yarn-numbr"),
        // 8-Conditionals/2-Switch/5-LiteralsMustBeUnique
        (
            main("1\nWTF?\nOMG 1\nVISIBLE 1\nOMG 1\nVISIBLE 2\nOIC"),
            "duplicate-case",
        ),
        // 9-Functions/9-TooManyArguments
        (main("HOW IZ I f YR a\nIF U SAY SO\nI IZ f YR 1 AN YR 2 MKAY"), "arity"),
    ] {
        assert_eq!(kind(&program), Some(want), "{program}");
    }
}

/// E60: what lci leaves to C's undefined or surprising behaviour, refused rather than guessed.
#[test]
fn what_lci_cannot_settle_is_refused() {
    for (lines, want) in [
        ("VISIBLE 1.5", "numbar"),
        ("VISIBLE SUM OF \"1.5\" AN 1", "numbar"),
        ("I HAS A b ITZ A BUKKIT", "bukkit"),
        ("VISIBLE SRS \"x\"", "srs"),
        ("VISIBLE I DUZ \"ls\"", "system-command"),
        ("CAN HAS STDIO?", "import"),
        ("SUM OF 1 AN 2\nVISIBLE IT", "it-expression"),
        ("VISIBLE \":(41)\"", "code-point"),
        ("VISIBLE SUM OF 9223372036854775807 AN 1", "overflow"),
        ("VISIBLE -007", "numbr-literal"),
        ("VISIBLE SUM OF \"010\" AN 1", "yarn-numbr"),
        ("BOTH OF 2 AN 1", "truth-width"),
        ("SUM OF 4294967296 AN 0\nO RLY?\nYA RLY\nVISIBLE 1\nOIC", "truth-width"),
        (
            "HOW IZ I f\nIF U SAY SO\nI HAS A g ITZ f\nBOTH SAEM f AN g",
            "func-compare",
        ),
        ("HOW IZ I f\nI IZ f MKAY\nIF U SAY SO\nI IZ f MKAY", "depth"),
        (
            "I HAS A s ITZ \"ab\"\nIM IN YR l\ns R SMOOSH s AN s MKAY\nIM OUTTA YR l",
            "yarn-size",
        ),
    ] {
        assert_eq!(kind(&main(lines)), Some(want), "{lines}");
    }
    let nested = format!("VISIBLE {}WIN", "NOT ".repeat(200));
    assert_eq!(kind(&main(&nested)), Some("depth"));
    assert_eq!(kind("\u{feff}HAI 1.3\nKTHXBYE\n"), Some("byte-order-mark"));
    assert_eq!(kind("HAI 1.3\n\0KTHXBYE\n"), Some("nul"));
}

/// lci keeps a YARN as written and expands it each time it is cast: a SMOOSH expands once, printing again.
#[test]
fn a_yarn_expands_each_time_it_is_cast() {
    let lines = "I HAS A x ITZ 3\nI HAS A s ITZ \"x=:{x}\"\nx R 4\nVISIBLE s\nVISIBLE SMOOSH \"a::\" AN \")\" MKAY";
    assert_eq!(run(&main(lines), "").unwrap(), "x=4\na\n\n");
}

/// lci's scoping is dynamic: a function sees its caller's variables.
#[test]
fn a_function_sees_its_callers_variables() {
    let lines =
        "HOW IZ I f\nVISIBLE v\nIF U SAY SO\nHOW IZ I g\nI HAS A v ITZ 7\nI IZ f MKAY\nIF U SAY SO\nI IZ g MKAY";
    assert_eq!(run(&main(lines), "").unwrap(), "7\n");
}

#[test]
fn the_port_holds() {
    let halts = main("VISIBLE SMOOSH \"HAI \" AN SUM OF 40 AN 2 MKAY");
    let loops = main("IM IN YR l\nIM OUTTA YR l");
    let floods = main("IM IN YR l\nVISIBLE \"x\"\nIM OUTTA YR l");
    let failures = conformance::check(
        &Lolcode,
        Programs {
            halts: (halts.as_bytes(), b"", b"HAI 42\n"),
            loops: loops.as_bytes(),
            floods: floods.as_bytes(),
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
