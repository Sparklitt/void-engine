//! The Omgrofl programs published on the esolangs.org wiki page "Omgrofl" (CC0: hello, `FizzBuzz`, the addition snippet
//! wrapped to print its sum) and our own, one per part of the language (`tests/programs/`); every expected output is
//! what the reference (`OlegSmelov/omgrofl-interpreter` at 6c62162, run by Java 21) prints for the program, its standard
//! input the `.in` file or nothing. Then what this interpreter refuses (E90) and the port's conformance suite.

use void_omgrofl::Omgrofl;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &[u8], input: &[u8]) -> Result<Vec<u8>, RunError> {
    Omgrofl.run(program, input, Budget::default()).map(|r| r.output)
}

macro_rules! reference {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_bytes!(concat!("programs/", $name, ".omgrofl"));
            let output = include_bytes!(concat!("programs/", $name, ".out"));
            assert_eq!(run(program, b"").unwrap(), output);
        }
    )*};
}

reference! {
    // The wiki's programs.
    hello: "hello",
    fizzbuzz: "fizzbuzz",
    addition: "addition",
    // Keywords and variables in any case, tabs, blank lines, a shebang, `to /dev/null`, `-0` and `007`, `afk`.
    case: "case",
    // `n00b`, `l33t` and `haxor`, and both on an empty deque.
    deque: "deque",
    // `lmao` and `roflmao` wrap at a byte; a `4` loop's variable steps past 255 and below 0.
    wrap: "wrap",
    // `tldr` from inside a `wtf` leaves the innermost loop; `stfu` ends the program inside a loop.
    exit: "exit",
    // A `4` loop with equal bounds, bounds read once, a body that moves the variable, a loop counting down.
    for_loop: "for",
}

/// `stfw` reads a byte of the input, then 255 at its end, every time.
#[test]
fn input() {
    let program = include_bytes!("programs/input.omgrofl");
    let input = include_bytes!("programs/input.in");
    let output = include_bytes!("programs/input.out");
    assert_eq!(run(program, input).unwrap(), output);
}

/// E90: what the reference refuses or reads another way is refused, with the byte offset.
#[test]
fn what_the_reference_cannot_settle_is_refused() {
    for (program, kind, at) in [
        // The reference refuses these while parsing.
        (&b"lol iz 1 w00t a comment after a statement"[..], "trailing", 9),
        (b"lol iz 1\nrofl lol lol", "trailing", 18),
        (b"lol iz 256", "value", 7),
        (b"lol iz -1", "value", 7),
        (b"lol iz +1", "value", 7),
        (b"lol iz lul", "value", 7),
        (b"lol iz", "missing-operand", 6),
        (b"lol is 1", "operator", 4),
        (b"lol to /dev/zero", "operator", 4),
        (b"rofl 65", "variable", 5),
        (b"lol iz 1\n4 lol IZ 1 2 3\nbrb", "operator", 15),
        (b"lol iz 1\n4 lol iz 1 to 3\nbrb", "operator", 20),
        (b"wtf 1 iz bigger 0\nbrb", "operator", 9),
        (b"lmfao lol", "unknown-command", 0),
        (b"brb", "unmatched-brb", 0),
        (b"rtfm\ntldr", "missing-brb", 9),
        (b"tldr", "break-outside-loop", 0),
        (b"wtf 1 iz liek 1\n tldr\nbrb", "break-outside-loop", 17),
        // Bytes the reference reads as white space, line ends or UTF-8.
        (b"lol iz 1\r\nrofl lol", "byte", 8),
        (b"lol iz 1\x0brofl lol", "byte", 8),
        (b"w00t \xC3\xA9", "byte", 5),
        // The reference fails on these while running.
        (b"rofl lol", "uninitialised", 0),
        (b"lol iz 1\nwtf lool iz liek lol\nbrb", "uninitialised", 9),
        (b"lmao lol", "uninitialised", 0),
        (b"n00b lol", "uninitialised", 0),
        (b"4 lol iz lool 2 3\nbrb", "uninitialised", 0),
        // A `4` loop's variable outside a byte: the reference prints `?`, or fails to sleep.
        (b"4 lol iz 1 2 0\nbrb\nrofl lol", "print-range", 19),
        (b"4 lol iz 254 2 255\nbrb\nrofl lol", "print-range", 23),
        (b"4 lol iz 1 2 0\nbrb\nafk lol", "sleep-range", 19),
    ] {
        assert_eq!(
            run(program, b""),
            Err(RunError::Program { kind, at: Some(at) }),
            "{:?}",
            String::from_utf8_lossy(program)
        );
    }
}

/// Blocks nest at most 128 deep, so no program can exhaust the stack.
#[test]
fn nesting_is_bounded() {
    let deep = |n: usize| [&b"rtfm\n".repeat(n)[..], &b"stfu\n"[..], &b"brb\n".repeat(n)[..]].concat();
    assert_eq!(run(&deep(128), b"").unwrap(), b"");
    assert_eq!(
        run(&deep(129), b""),
        Err(RunError::Program {
            kind: "depth",
            at: Some(128 * 5)
        })
    );
}

#[test]
fn port_conformance() {
    let failed = conformance::check(
        &Omgrofl,
        Programs {
            halts: (b"lol iz 97\nrofl lol\n", b"", b"a"),
            loops: b"rtfm\nbrb\n",
            floods: b"lol iz 42\nrtfm\n rofl lol\nbrb\n",
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
}
