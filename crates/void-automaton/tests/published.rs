//! Rows of elementary automata from the OEIS: A006978 (Rule 110 from a single cell, each row read as a binary
//! number) and A070952 (the cells on in each row of Rule 30 from a single cell). The machine prints the cells on per
//! row, so Rule 110's expected counts are the bits set in A006978's numbers. Then the refusals and the port's suite.

#![expect(clippy::unreadable_literal, reason = "the OEIS terms as the OEIS prints them")]

use void_automaton::Automaton;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str) -> Result<String, RunError> {
    Automaton
        .run(program.as_bytes(), b"", Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn tokens(counts: impl IntoIterator<Item = u32>) -> String {
    let body: Vec<String> = counts
        .into_iter()
        .enumerate()
        .map(|(k, n)| format!("\"m-{k}-px\":{{\"px\":{n}}}"))
        .collect();
    format!("{{\"site\":{{\"tokens\":{{{}}}}}}}", body.join(","))
}

/// A006978, terms 1 to 30 (oeis.org/A006978/b006978.txt).
const A006978: [u64; 30] = [
    1, 3, 7, 13, 31, 49, 115, 215, 509, 775, 1805, 3359, 7985, 12659, 29655, 54909, 130759, 197581, 460383, 855793,
    2038675, 3227319, 7562237, 14149127, 33304077, 50625055, 118279729, 220060275, 523730647, 830325757,
];

/// A070952, terms 0 to 24 (oeis.org/A070952).
const A070952: [u32; 25] = [
    1, 3, 3, 6, 4, 9, 5, 12, 7, 12, 11, 14, 12, 19, 13, 22, 15, 19, 20, 24, 21, 23, 23, 28, 26,
];

#[test]
fn rule_110_grows_as_the_oeis_says() {
    let program = "rule 110 ; the mosaic's rule\nwidth 32\ngenerations 29\nprefix m\n";
    assert_eq!(run(program).unwrap(), tokens(A006978.map(u64::count_ones)));
}

#[test]
fn rule_30_from_a_centred_seed() {
    let seed = format!("{}#{}", ".".repeat(32), ".".repeat(31));
    let program = format!("rule 30\nwidth 64\ngenerations 24\nseed {seed}\nprefix m\n");
    assert_eq!(run(&program).unwrap(), tokens(A070952));
}

#[test]
fn what_is_no_program_is_refused() {
    for (program, kind) in [
        ("rule 110\nwidth 8\ngenerations 1\n", "missing-key"),
        ("rule 110\nrule 30\nwidth 8\ngenerations 1\nprefix m\n", "repeated-key"),
        ("colour 3\nrule 110\nwidth 8\ngenerations 1\nprefix m\n", "unknown-key"),
        ("rule 256\nwidth 8\ngenerations 1\nprefix m\n", "rule-range"),
        ("rule 110\nwidth 0\ngenerations 1\nprefix m\n", "width-range"),
        ("rule 110\nwidth 65537\ngenerations 1\nprefix m\n", "width-range"),
        ("rule -1\nwidth 8\ngenerations 1\nprefix m\n", "number"),
        ("rule 110\nwidth 4\nseed #..\ngenerations 1\nprefix m\n", "seed"),
        ("rule 110\nwidth 3\nseed #x.\ngenerations 1\nprefix m\n", "seed"),
        ("rule 110\nwidth 8\ngenerations 1\nprefix Mosaic\n", "prefix"),
    ] {
        assert!(
            matches!(run(program), Err(RunError::Program { kind: k, .. }) if k == kind),
            "{program}"
        );
    }
}

#[test]
fn the_port_holds() {
    let failures = conformance::check(
        &Automaton,
        Programs {
            halts: (
                b"rule 110\nwidth 4\ngenerations 1\nprefix m\n",
                b"",
                b"{\"site\":{\"tokens\":{\"m-0-px\":{\"px\":1},\"m-1-px\":{\"px\":2}}}}",
            ),
            loops: b"rule 110\nwidth 65536\ngenerations 1000000\nprefix m\n",
            floods: b"rule 0\nwidth 1\ngenerations 1000000\nprefix m\n",
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
