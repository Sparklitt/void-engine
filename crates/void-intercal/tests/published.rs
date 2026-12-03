//! INTERCAL programs and their output. The truth-machines are published on the esolangs.org wiki page
//! "Truth-machine" (CC0); C-INTERCAL runs them with its system library and its extensions, which this interpreter
//! refuses. The programs in `programs/` exercise each statement, operator and format; their expected output
//! (`.out`, for the input in `.in`) is what C-INTERCAL 0.34 prints for them, compiled with `ick -b`. Then Miss
//! Manners, the refusals, and the port's conformance suite.

use void_intercal::Intercal;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str, input: &str) -> Result<Vec<u8>, RunError> {
    Intercal
        .run(program.as_bytes(), input.as_bytes(), Budget::default())
        .map(|r| r.output)
}

fn kind(program: &str, input: &str) -> Option<&'static str> {
    match run(program, input) {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

macro_rules! programs {
    ($($test:ident: $name:literal, $input:expr),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_str!(concat!("programs/", $name, ".i"));
            let expected: &[u8] = include_bytes!(concat!("programs/", $name, ".out"));
            assert_eq!(run(program, $input).unwrap(), expected);
        }
    )*};
}

programs! {
    butchered_roman_numerals: "roman", "",
    numerals_past_sixteen_bits_with_overbars: "bigroman", "",
    mingle_select_and_the_unary_operators: "ops", "",
    next_resume_and_forget: "flow", "",
    come_from_a_label_an_abstained_line_and_a_next: "comefrom", "",
    stash_retrieve_ignore_and_remember: "stash", "",
    abstain_and_reinstate_by_label_and_gerund: "abstain", "",
    the_turing_text_model_out: "text", "",
    spelled_numbers_and_the_turing_text_model_in: "input", include_str!("programs/input.in"),
    the_end_of_the_input_reads_as_256: "eof", include_str!("programs/eof.in"),
    comments_are_statements_that_never_run: "splatok", "",
    text_before_the_first_statement: "lead", "",
}

/// esolangs.org, "Truth-machine", INTERCAL-72: it calls (1020) from the system library, which C-INTERCAL appends
/// and this interpreter does not have.
#[test]
fn the_intercal_72_truth_machine_needs_the_system_library() {
    let program = "PLEASE DO(1)NEXT\n   (3)DO FORGET #1\n   DO READ OUT #1\n   DO (3)NEXT\n(1)PLEASE DO(2)NEXT\n   \
                   DO NOT FORGET #1\n   DO READ OUT #0\n   PLEASE GIVE UP\n(2)DO WRITE IN .1\nDO (1020)NEXT\nDO RESUME .1\n";
    assert_eq!(kind(program, "ZERO\n"), Some("system-library"));
}

/// esolangs.org, "Truth-machine", C-INTERCAL: a computed COME FROM, one of C-INTERCAL's extensions.
#[test]
fn the_c_intercal_truth_machine_uses_a_computed_come_from() {
    let program = " DO WRITE IN .1 DO COME FROM .1 (1) DO READ OUT .1 PLEASE GIVE UP\n";
    assert_eq!(kind(program, "ONE\n"), Some("unsupported"));
}

/// `perpet.c`: with n statements and p of them polite, (n-1)/p >= 5 is rude and n/p < 3 fawning, from 3 statements.
#[test]
fn miss_manners() {
    let program = |n: usize, polite: usize| {
        (0..n)
            .map(|i| {
                if i < polite {
                    "PLEASE .1 <- #1\n"
                } else {
                    "DO .1 <- #1\n"
                }
            })
            .collect::<String>()
            + "DO GIVE UP\n"
    };
    // Each pair (statements, PLEASEs) with C-INTERCAL 0.34's verdict, the GIVE UP included.
    for (n, p, verdict) in [
        (3, 0, Some("insufficiently-polite")),
        (3, 1, None),
        (3, 2, Some("overly-polite")),
        (6, 1, Some("insufficiently-polite")),
        (6, 2, None),
        (12, 2, Some("insufficiently-polite")),
        (12, 3, None),
        (12, 4, None),
        (12, 5, Some("overly-polite")),
    ] {
        assert_eq!(kind(&program(n - 1, p), ""), verdict, "{n} statements, {p} polite");
    }
    assert_eq!(kind("DO .1 <- #1\nDO GIVE UP\n", ""), None);
}

/// Each (program, input, kind): C-INTERCAL 0.34 refuses each program too, except `unset-element`, `random` and the
/// computed ABSTAIN, which it runs.
const REFUSALS: &[(&str, &str, &str)] = &[
    ("DO .1 <- #1\nPLEASE .2 <- .1\nDO .3 <- .2\n", "", "fell-off-the-edge"),
    ("DO (1) NEXT\nPLEASE GIVE UP\n(1) DO RESUME #0\n", "", "resume-zero"),
    (
        "DO (1) NEXT\nPLEASE GIVE UP\n(1) DO RESUME #2\n",
        "",
        "next-stack-ruptured",
    ),
    ("(1) DO (1) NEXT\n", "", "next-stack-overflow"),
    ("DO RETRIEVE .1\nPLEASE GIVE UP\n", "", "retrieve-unstashed"),
    ("DO ,1 <- #2\nPLEASE ,1 SUB #3 <- #1\nDO GIVE UP\n", "", "subscript"),
    ("DO ,1 <- #2\nPLEASE .1 <- ,1 SUB #1\nDO GIVE UP\n", "", "unset-element"),
    ("DO ,1 <- #0\nPLEASE GIVE UP\n", "", "dimension-zero"),
    ("DO :1 <- '#65535$#65535'$#0\nPLEASE GIVE UP\n", "", "mingle-overflow"),
    ("DO .1 <- #1$#1\nPLEASE .1 <- '#65535$#0'\nDO GIVE UP\n", "", "overflow"),
    ("DO WRITE IN .1\nPLEASE GIVE UP\n", "SEVENTY\n", "not-a-number"),
    ("DO WRITE IN .1\nPLEASE GIVE UP\n", "", "end-of-input"),
    ("DO %50 .1 <- #1\nPLEASE GIVE UP\n", "", "random"),
    ("DO %100 .1 <- #1\nPLEASE GIVE UP\n", "", "chance-range"),
    ("DO .1 <- #65536\nPLEASE GIVE UP\n", "", "constant-range"),
    ("DO (2) NEXT\nPLEASE GIVE UP\n", "", "missing-label"),
    ("(1) DO GIVE UP\n(1) PLEASE GIVE UP\n", "", "duplicate-label"),
    ("(0) DO GIVE UP\n", "", "label-range"),
    (
        "(1) DO GIVE UP\nPLEASE COME FROM (1)\nDO COME FROM (1)\n",
        "",
        "come-from-shared",
    ),
    ("DO READ OUT .&1\nPLEASE GIVE UP\n", "", "splat"),
    ("DO ABSTAIN #2 FROM NEXTING\nPLEASE GIVE UP\n", "", "unsupported"),
    ("DO .1 <- #1 WHILE .2 <- #2\nPLEASE GIVE UP\n", "", "unsupported"),
    ("MAYBE DO GIVE UP\n", "", "unsupported"),
];

#[test]
fn what_c_intercal_refuses_is_refused() {
    for &(program, input, expected) in REFUSALS {
        assert_eq!(kind(program, input), Some(expected), "{program}");
    }
}

/// Errors name the statement's byte offset, never its text.
#[test]
fn errors_name_the_statement() {
    let ran = run(
        "DO .1 <- #1\nPLEASE NOTE ABOUT TO FAIL\nDO .2 <- #2\nDO READ OUT !1\n",
        "",
    );
    assert_eq!(
        ran,
        Err(RunError::Program {
            kind: "splat",
            at: Some(50)
        })
    );
}

#[test]
fn passes_the_port_conformance_suite() {
    let programs = Programs {
        halts: (b"PLEASE READ OUT #1\nDO GIVE UP\n", b"", b" \nI\n"),
        loops: b"(1) PLEASE FORGET #1\nDO (1) NEXT\n",
        floods: b"(1) PLEASE READ OUT #1\nDO FORGET #1\nDO (1) NEXT\n",
    };
    assert_eq!(conformance::check(&Intercal, programs), []);
}
