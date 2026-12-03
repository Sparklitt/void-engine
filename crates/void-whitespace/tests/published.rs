//! Whitespace programs published on the esolangs.org wiki page "Whitespace" (CC0), written there with ␠ ␉ ␊ for
//! space, tab and line feed, as here; their output is the one the reference interpreter (whitespace 1.0.0b8 on
//! `PyPI`) prints, or for the truth-machine, the one its definition gives. Then the language's other instructions
//! as the specification (`wspace`'s tutorial and `Input.hs`, version 0.3) defines them, the refusals, and the port's
//! conformance suite.

use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};
use void_whitespace::Whitespace;

/// The program the wiki's notation spells: ␠ ␉ ␊ are the tokens, every other character (layout included) a comment.
fn ws(notation: &str) -> Vec<u8> {
    notation
        .chars()
        .filter_map(|c| match c {
            '␠' => Some(b' '),
            '␉' => Some(b'\t'),
            '␊' => Some(b'\n'),
            _ => None,
        })
        .collect()
}

fn run(notation: &str, input: &str) -> Result<String, RunError> {
    Whitespace
        .run(&ws(notation), input.as_bytes(), Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn refused(notation: &str, input: &str) -> Option<(&'static str, Option<usize>)> {
    match run(notation, input) {
        Err(RunError::Program { kind, at }) => Some((kind, at)),
        _ => None,
    }
}

const HELLO_WORLD: &str = "
Hello,␠world!␠␠␉␠␠␉␠␠␠␊
␉␊␠␠
␠␠␠␉␉␠␠␉␠␉␊
␉␊␠␠
␠␠␠␉␉␠␉␉␠␠␊
␉␊␠␠
␠␠␠␉␉␠␉␉␠␠␊
␉␊␠␠
␠␠␠␉␉␠␉␉␉␉␊
␉␊␠␠
␠␠␠␉␠␉␉␠␠␊
␉␊␠␠
␠␠␠␉␠␠␠␠␠␊
␉␊␠␠
␠␠␠␉␉␉␠␉␉␉␊
␉␊␠␠
␠␠␠␉␉␠␉␉␉␉␊
␉␊␠␠
␠␠␠␉␉␉␠␠␉␠␊
␉␊␠␠
␠␠␠␉␉␠␉␉␠␠␊
␉␊␠␠
␠␠␠␉␉␠␠␉␠␠␊
␉␊␠␠
␊␊␊
";

const TRUTH_MACHINE: &str = "
␠␠␠␊
␠␊␠
␉␊␉␉
␉␉␉
␊␉␠␠␊
␊␠␠␉␊
␠␠␠␉␊
␉␊␠␉
␊␠␊␉␊
␊␠␠␠␊
␠␠␠␊
␉␊␠␉
␊␊␊
";

const CAT: &str = "
␊␠␠␠
␊␠␠␠␉
␊␉
␊␉␠␠␠␠␉
␊␉␉␉␉
␊␠␠␠␠␠␉
␊␉␉␉
␊␉␠␉
␊
␊␠
␊␠
␊
␊␠␠␉
␊
␊
␊
␊
";

#[test]
fn hello_world() {
    assert_eq!(run(HELLO_WORLD, "").unwrap(), "Hello, world");
}

#[test]
fn the_truth_machine_prints_zero_once() {
    assert_eq!(run(TRUTH_MACHINE, "0\n").unwrap(), "0");
}

/// The truth-machine prints 1 forever on 1: the output budget stops it (E02).
#[test]
fn the_truth_machine_prints_one_forever() {
    let small = Budget {
        steps: 10_000,
        output_bytes: 16,
    };
    let ran = Whitespace.run(&ws(TRUTH_MACHINE), b"1\n", small);
    assert_eq!(ran, Err(RunError::OutputBudget { bytes: 16 }));
}

/// The cat program echoes until the input ends; at the end, reading a character fails in both references.
#[test]
fn cat_reads_until_the_input_ends() {
    assert_eq!(refused(CAT, "abc").map(|r| r.0), Some("end-of-input"));
}

/// Copy (␠␉␠ n) pushes the nth item, 0 the top; slide (␠␉␊ n) drops n items under the top (version 0.3).
#[test]
fn copy_and_slide() {
    let one_two_three = "␠␠␠␉␊ ␠␠␠␉␠␊ ␠␠␠␉␉␊";
    let copy = format!("{one_two_three} ␠␉␠␠␉␠␊ ␉␊␠␉ ␊␊␊");
    assert_eq!(run(&copy, "").unwrap(), "1");
    let slide = format!("␠␠␠␉␉␉␊ {one_two_three} ␠␉␊␠␉␠␊ ␉␠␠␠ ␉␊␠␉ ␊␊␊");
    assert_eq!(run(&slide, "").unwrap(), "10");
}

/// Division and modulo floor, as Haskell's `div` and `mod` (wspace) and Python's `//` and `%` do: -7 by 2.
#[test]
fn division_floors() {
    let minus_seven_two = "␠␠␉␉␉␉␊ ␠␠␠␉␠␊";
    assert_eq!(run(&format!("{minus_seven_two} ␉␠␉␠ ␉␊␠␉ ␊␊␊"), "").unwrap(), "-4");
    assert_eq!(run(&format!("{minus_seven_two} ␉␠␉␉ ␉␊␠␉ ␊␊␊"), "").unwrap(), "1");
}

/// Subroutines and the heap: store 65 at 0, call a routine that retrieves and prints it, return, end.
#[test]
fn call_return_and_the_heap() {
    let program = "␠␠␠␊ ␠␠␠␉␠␠␠␠␠␉␊ ␉␉␠ ␊␠␉␉␊ ␊␊␊ ␊␠␠␉␊ ␠␠␠␊ ␉␉␉ ␉␊␠␠ ␊␉␊";
    assert_eq!(run(program, "").unwrap(), "A");
}

/// Reading: a character goes to the heap as its code, a line as its decimal number.
#[test]
fn reads_characters_and_numbers() {
    let program = "␠␠␠␊ ␉␊␉␠ ␠␠␠␉␊ ␉␊␉␉ ␠␠␠␊ ␉␉␉ ␠␠␠␉␊ ␉␉␉ ␉␠␠␠ ␉␊␠␉ ␊␊␊";
    assert_eq!(run(program, "é -12 \n").unwrap(), "221");
}

#[test]
fn what_the_specification_leaves_open_is_refused() {
    let push_big = format!("␠␠␠␉{}␊", "␠".repeat(62));
    for (program, input, kind, at) in [
        ("␉␊␠␉", "", "empty-stack", Some(0)),
        ("␠␠␠␉␊", "", "no-end", None),
        ("␊␠␊␉␊", "", "missing-label", Some(0)),
        ("␠␠␠␉␊ ␠␠␠␊ ␉␠␉␠ ␊␊␊", "", "division-by-zero", Some(9)),
        ("␠␠␠␊ ␉␉␉ ␊␊␊", "", "heap-unset", Some(4)),
        ("␠␠␉␉␊ ␉␉␉ ␊␊␊", "", "negative-address", Some(5)),
        ("␠␠␉␉␊ ␉␊␠␠ ␊␊␊", "", "invalid-character", Some(5)),
        (&format!("{push_big} ␠␊␠ ␉␠␠␠ ␊␊␊"), "", "overflow", Some(70)),
        (&format!("␠␠{}␊", "␉".repeat(65)), "", "overflow", Some(0)),
        ("␠␠␠␉", "", "unterminated", Some(0)),
        ("␉␉␊", "", "unknown-instruction", Some(0)),
        ("␠␠␠␊ ␉␊␉␠ ␊␊␊", "", "end-of-input", Some(4)),
        ("␠␠␠␊ ␉␊␉␉ ␊␊␊", "+5\n", "not-a-number", Some(4)),
        ("␠␠␠␊ ␉␊␉␉ ␊␊␊", "\u{ff}", "not-a-number", Some(4)),
        ("␊␉␊", "", "return-outside-call", Some(0)),
        ("␠␠␠␊ ␠␉␠␠␉␊ ␊␊␊", "", "empty-stack", Some(4)),
        ("␠␠␠␊ ␠␉␠␉␉␊ ␊␊␊", "", "negative-argument", Some(4)),
    ] {
        assert_eq!(refused(program, input), Some((kind, at)), "{kind}");
    }
}

/// Bytes that are no space, tab or line feed are comments, carriage returns included.
#[test]
fn every_other_byte_is_a_comment() {
    let program = b"push\r ;  \t\x00\nprint\t\n \t\xff\n\n\n";
    let ran = Whitespace.run(program, b"", Budget::default()).unwrap();
    assert_eq!(ran.output, b"1");
    let read = Whitespace.run(&ws("␠␠␠␊ ␉␊␉␠ ␊␊␊"), b"\xff", Budget::default());
    assert!(matches!(
        read,
        Err(RunError::Program {
            kind: "input-not-utf8",
            ..
        })
    ));
}

#[test]
fn passes_the_port_conformance_suite() {
    let programs = Programs {
        halts: (&ws("␠␠␠␉␉␠␉␠␠␠␊ ␉␊␠␠ ␊␊␊"), b"", b"h"),
        loops: &ws("␊␠␠␊ ␊␠␊␊"),
        floods: &ws("␊␠␠␊ ␠␠␠␉␊ ␉␊␠␉ ␊␠␊␊"),
    };
    assert_eq!(conformance::check(&Whitespace, programs), []);
}
