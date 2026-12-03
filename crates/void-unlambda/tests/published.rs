//! The Unlambda programs published on the esolangs.org wiki page "Unlambda" (CC0: hello, the two palindromes) and our
//! own, one per part of the language (`tests/programs/`); every expected output is what the reference
//! (`haskellPackages.unlambda` 0.1.4.2) prints for the program followed on its standard input by the `.in` file.
//! Then what this interpreter refuses (E72) and the port's conformance suite.

use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};
use void_unlambda::Unlambda;

fn run(program: &[u8], input: &[u8]) -> Result<Vec<u8>, RunError> {
    Unlambda.run(program, input, Budget::default()).map(|r| r.output)
}

macro_rules! reference {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_bytes!(concat!("programs/", $name, ".unl"));
            let output = include_bytes!(concat!("programs/", $name, ".out"));
            assert_eq!(run(program, b"").unwrap(), output);
        }
    )*};
}

reference! {
    // The wiki's programs.
    hello: "hello",
    palindrome_exit: "palindrome-e",
    palindrome_delay: "palindrome-d",
    // `s`, `k`, `i` and `v`.
    combinators: "combinators",
    // `d` keeps its operand unevaluated until the promise is applied.
    delay: "delay",
    // `c`: the continuation is taken twice, so the operand prints twice.
    callcc: "callcc",
    // `e` ends the program in the middle of an expression.
    exit: "exit",
    // `#` comments and `r`.
    comment: "comment",
}

/// `@` reads a character, `|` gives it back, `?x` compares it.
#[test]
fn input() {
    let program = include_bytes!("programs/input.unl");
    let input = include_bytes!("programs/input.in");
    let output = include_bytes!("programs/input.out");
    assert_eq!(run(program, input).unwrap(), output);
}

/// E72: what the reference fails on, or reads as its input, is refused with the byte offset.
#[test]
fn what_the_reference_cannot_settle_is_refused() {
    for (program, input, kind, at) in [
        // The reference fails: an upper-case builtin, an unknown sign, a program cut short.
        (&b"`.aI"[..], &b""[..], "unknown-operator", Some(3)),
        (b"`.a%", b"", "unknown-operator", Some(3)),
        (b"`.a", b"", "end-of-file", Some(3)),
        (b"", b"", "end-of-file", Some(0)),
        (b"`.", b"", "end-of-file", Some(2)),
        // The reference reads what follows the expression as its input.
        (b"`.ai`.bi", b"", "trailing", Some(4)),
        (b"`.\xC3\xA9i", b"", "non-ascii", Some(2)),
        (b"`@i", b"\xC3\xA9", "input", Some(0)),
    ] {
        assert_eq!(run(program, input), Err(RunError::Program { kind, at }), "{program:?}");
    }
    // Whitespace and comments may follow the expression; non-ASCII bytes may sit in a comment.
    assert_eq!(run(b"`.ai # \xC3\xA9\n\n", b"").unwrap(), b"a");
}

#[test]
fn port_conformance() {
    let failed = conformance::check(
        &Unlambda,
        Programs {
            halts: (b"`.ai", b"", b"a"),
            // `sii` applied to itself reduces to itself, forever.
            loops: b"```sii``sii",
            // The wiki's looping counter: it prints a growing line of stars, line after line.
            floods: b"``ci`.*`c`.*r",
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
}
