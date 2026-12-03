//! The Thue programs published on the esolangs.org wiki page "Thue" (CC0): "Hello World", the binary increment, the
//! truth-machine and the unary to decimal converter (`tests/programs/unary.t`). Then our own programs, a scribe that
//! rewrites placeholders and prints a line back as the stage's palimpsest does, and the reading of lines. Every
//! expected output is what `thue.rb` (the reference) printed, the same in
//! five runs of its random order. Then what this interpreter refuses (E81), and the port's conformance suite.

use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};
use void_thue::Thue;

const HELLO_WORLD: &[u8] = b"a::=~Hello World!\n::=\na\n";

/// Leaves 10000000000 in its state and prints nothing.
const INCREMENT: &[u8] = b"1_::=1++\n0_::=1\n\n01++::=10\n11++::=1++0\n\n_0::=_\n_1++::=10\n\n::=\n\n_1111111111_\n";

const TRUTH_MACHINE: &[u8] = b"*::=:::\n1::=1_\n_::=~1\n0::=~0\n::=\n*\n";

/// Rewrites itself for ever, printing nothing.
const LOOPS: &[u8] = b"a::=a\n::=\na\n";

/// Prints `x` for ever: `b` prints and leaves `a`, which becomes `ba`.
const FLOODS: &[u8] = b"a::=ba\nb::=~x\n::=\na\n";

fn run(program: &[u8], input: &[u8]) -> Result<Vec<u8>, RunError> {
    Thue.run(program, input, Budget::default()).map(|r| r.output)
}

fn refused(program: &[u8], input: &[u8]) -> Option<(&'static str, Option<usize>)> {
    match run(program, input) {
        Err(RunError::Program { kind, at }) => Some((kind, at)),
        _ => None,
    }
}

#[test]
fn published() {
    assert_eq!(run(HELLO_WORLD, b"").unwrap(), b"Hello World!");
    assert_eq!(run(INCREMENT, b"").unwrap(), b"");
    assert_eq!(run(TRUTH_MACHINE, b"0\n").unwrap(), b"0");
    let ones = Thue.run(
        TRUTH_MACHINE,
        b"1\n",
        Budget {
            steps: 100_000,
            output_bytes: 8,
        },
    );
    assert_eq!(ones, Err(RunError::OutputBudget { bytes: 8 }));
}

macro_rules! reference {
    ($($test:ident: $program:literal, $input:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_bytes!(concat!("programs/", $program, ".t"));
            let input = include_bytes!(concat!("programs/", $input, ".in"));
            let output = include_bytes!(concat!("programs/", $input, ".out"));
            assert_eq!(run(program, input).unwrap(), output);
        }
    )*};
}

reference! {
    // The wiki's unary to decimal converter, on thirteen stars.
    unary: "unary", "unary",
    // Placeholders rewritten, one inside another, and the line printed back through a head.
    scribe: "scribe", "scribe",
    // The head stops before a character it cannot print (a space) and an unknown placeholder: the output ends there.
    blocked: "scribe", "blocked",
    // Notes skipped, a line read after another, `~` alone printing a newline.
    io: "io", "io",
}

#[test]
fn reads_lines_as_ruby_chomps_them() {
    // A program's lines end in CR LF or LF; the body's lines are joined.
    let crlf = b"abc::=~joined\r\n::=\r\na\r\nb\r\nc\r\n";
    assert_eq!(run(crlf, b"").unwrap(), b"joined");
    // An input line loses its line feed, then one carriage return.
    let echo = b"x::=:::\nab::=~ab\n::=\nxb\n";
    assert_eq!(run(echo, b"a\r\n").unwrap(), b"ab");
    // A left side of white space ends the rules, whatever its right side holds.
    assert_eq!(run(b" \t::=~ignored\na::=~kept\n", b"").unwrap(), b"");
}

#[test]
fn refuses() {
    // thue.rb reads the program as UTF-8 and the state by characters: only ASCII is the same bytes in both.
    assert_eq!(
        refused("a::=~é\n::=\na\n".as_bytes(), b""),
        Some(("code-point", Some(5)))
    );
    assert_eq!(refused(TRUTH_MACHINE, "é\n".as_bytes()), Some(("code-point", None)));
    // A read after the last line: thue.rb's `gets` gives nil and it crashes.
    assert_eq!(refused(TRUTH_MACHINE, b""), Some(("input-end", None)));
}

#[test]
fn a_state_past_the_budget_stops() {
    let grows = b"a::=aa\n::=\na\n";
    let budget = Budget {
        steps: 1_000_000,
        output_bytes: 64,
    };
    assert_eq!(Thue.run(grows, b"", budget), Err(RunError::OutputBudget { bytes: 64 }));
}

#[test]
fn conformance() {
    let failed = conformance::check(
        &Thue,
        Programs {
            halts: (HELLO_WORLD, b"", b"Hello World!"),
            loops: LOOPS,
            floods: FLOODS,
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
}
