//! The Chicken programs published on the esolangs.org wiki page "Chicken" (CC0), written here as each line's count
//! of `chicken`, and our own programs (`tests/programs/`), one per area of the language; every expected output is
//! what chickenpy 0.1.0 (the reference) prints, its closing newline
//! left out. Then what this interpreter refuses where chickenpy and the original JavaScript part (E70), and the port's
//! conformance suite.

use void_chicken::Chicken;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

/// The language's one word, spelled by letters (see the crate's `parse::WORD`).
const WORD: &str = concat!('c', 'h', 'i', 'c', 'k', 'e', 'n');

/// The program whose lines hold these counts of `chicken`.
fn lines(counts: &[usize]) -> Vec<u8> {
    counts
        .iter()
        .flat_map(|&n| {
            let mut line = vec![WORD; n].join(" ").into_bytes();
            line.push(b'\n');
            line
        })
        .collect()
}

fn run(program: &[u8], input: &str) -> Result<String, RunError> {
    Chicken
        .run(program, input.as_bytes(), Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn refused(program: &[u8], input: &str) -> Option<(&'static str, Option<usize>)> {
    match run(program, input) {
        Err(RunError::Program { kind, at }) => Some((kind, at)),
        _ => None,
    }
}

/// The wiki's "Hello, world!": it keeps the string in the input register and reads its own code as a counter.
const HELLO_WORLD: &[usize] = &[
    20, 20, 4, 9, 11, 7, 10, 16, 16, 4, 3, 10, 17, 3, 10, 10, 13, 11, 12, 6, 0, 3, 14, 4, 21, 13, 16, 10, 15, 13, 6, 0,
    4, 18, 2, 2, 9, 11, 6, 0, 2, 11, 7, 12, 6, 0, 12, 3, 12, 7, 12, 6, 0, 10, 39, 3, 8, 11, 6, 0,
];

#[test]
fn published() {
    assert_eq!(run(&lines(HELLO_WORLD), "").unwrap(), "Hello world");
    // Quine: one `chicken`, which prints itself.
    assert_eq!(run(&lines(&[1]), "").unwrap(), WORD);
    // Cat: push 1, then `pick` from the memory (the empty line) at 1, the input.
    assert_eq!(run(&lines(&[11, 6, 0]), "abc").unwrap(), "abc");
}

macro_rules! reference {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_bytes!(concat!("programs/", $name, ".chicken"));
            let output = include_str!(concat!("programs/", $name, ".out"));
            assert_eq!(run(program, "").unwrap(), output);
        }
    )*};
}

reference! {
    // `rooster`, `fox` (to a negative number), `add`, and `true` added as 1.
    arithmetic: "arithmetic",
    // A string added to a number either way round.
    concat: "concat",
    // `BBQ` and two characters joined.
    bbq: "bbq",
    // `pick` reads lines of the program itself, a number and an opcode.
    code: "code",
    // `peck` writes over a line of the program, `pick` reads it back.
    store: "store",
    // A counter in the input register and `fr` jumping back until it is 0.
    jump_back: "loop",
}

/// `pick` from the input (1) by index, and from the memory at the input register (0, 1).
#[test]
fn input() {
    let program = include_bytes!("programs/input.chicken");
    let input = include_str!("programs/input.in");
    let output = include_str!("programs/input.out");
    assert_eq!(run(program, input).unwrap(), output);
}

/// The byte offset where line `i` of the program with these counts starts.
fn line(counts: &[usize], i: usize) -> usize {
    lines(&counts[..i]).len()
}

/// E70: where chickenpy and the original JavaScript part, or chickenpy crashes, the run is refused at the line.
#[test]
fn what_the_implementations_disagree_on_is_refused() {
    // 99 to the 8th is past 2^53: JavaScript rounds it, chickenpy does not. The seventh `rooster` overflows.
    let mut big = vec![109; 8];
    big.extend([4; 7]);
    for (counts, input, kind, at) in [
        (big.as_slice(), "", "overflow", Some(14)),
        (&[1, 1, 5], "", "bool-text", None),
        (&[1, 1, 5, 1, 2], "", "bool-text", Some(4)),
        (&[1, 15, 5], "", "mixed-compare", Some(2)),
        (&[1, 11, 3], "", "not-a-number", Some(2)),
        (&[13, 11, 11, 8], "", "data-opcode", None),
        (&[1, 11, 11, 8], "", "executes-data", None),
        (&[11, 30, 8], "", "jump-range", Some(2)),
        (&[30, 6, 0], "", "load-range", Some(1)),
        (&[10, 6, 0], "", "load-range", Some(1)),
        (&[15, 6, 1], "", "load-range", Some(1)),
        (&[10, 6, 15], "", "load-source", Some(1)),
        (&[11, 10, 7], "", "store-range", Some(2)),
        (&[1, 1, 5, 6, 0], "", "bool-index", Some(3)),
        (&[10, 9], "", "char-range", Some(1)),
        (&[138, 9], "", "char-range", Some(1)),
        (&[65_546, 9], "", "char-range", Some(1)),
        (&[], "", "opcode-text", None),
        // `add` pops the exit and itself, and the run reaches the end of the memory.
        (&[2], "", "off-the-end", None),
        (&[1], "\u{1F95A}", "input", None),
    ] {
        let want = (kind, at.map(|i| line(counts, i)));
        assert_eq!(refused(&lines(counts), input), Some(want), "{counts:?}");
    }
    assert_eq!(refused(b"chicken Chicken\n", ""), Some(("not-chicken", Some(8))));
    assert_eq!(refused(b"chicken\r\n", ""), Some(("not-chicken", Some(0))));
}

#[test]
fn port_conformance() {
    // Loops: push 1 and 0 - 5, then `fr` back to the start, forever.
    let loops = lines(&[11, 10, 15, 3, 8]);
    // Floods: adds `chicken` to a string and jumps back to add another, forever.
    let floods = lines(&[1, 1, 2, 11, 10, 17, 3, 8]);
    let failed = conformance::check(
        &Chicken,
        Programs {
            halts: (&lines(&[1]), b"", WORD.as_bytes()),
            loops: &loops,
            floods: &floods,
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
}
