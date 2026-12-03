//! Befunge-93 programs from the language's published examples (the esolangs.org wiki and Wikipedia pages on
//! Befunge), with the output their pages give, then the port's conformance suite.

use void_befunge::Befunge;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str, input: &str) -> Result<Vec<u8>, RunError> {
    Befunge
        .run(program.as_bytes(), input.as_bytes(), Budget::default())
        .map(|r| r.output)
}

#[test]
fn hello_world_one_line() {
    assert_eq!(run("64+\"!dlroW ,olleH\">:#,_@", "").unwrap(), b"Hello, World!\n");
}

#[test]
fn hello_world_wikipedia() {
    let program = " >25*\"!dlrow ,olleH\":v\n                  v:,_@\n                  >  ^\n";
    assert_eq!(run(program, "").unwrap(), b"Hello, world!\n");
}

#[test]
fn adds_two_numbers_read_from_input() {
    assert_eq!(run("&&+.@", "3 4").unwrap(), b"7 ");
}

#[test]
fn the_quine_prints_itself() {
    let quine = "01->1# +# :# 0# g# ,# :# 5# 8# *# 4# +# -# _@";
    assert_eq!(run(quine, "").unwrap(), quine.as_bytes());
}

#[test]
fn self_modifying_code_runs_what_p_wrote() {
    // `p` writes `@` (64) at (7, 0), over the `1`, which the pointer reaches next: the program halts there.
    assert_eq!(run("88*70p 1.@", "").unwrap(), b"");
}

/// E34: `?` would pick a direction at random; two builds would differ.
#[test]
fn random_direction_is_refused() {
    assert_eq!(
        run("?@", ""),
        Err(RunError::Program {
            kind: "random",
            at: Some(0)
        })
    );
}

#[test]
fn what_the_specification_leaves_open_is_refused() {
    for (program, kind) in [
        ("10/@", "division-by-zero"),
        ("10%@", "division-by-zero"),
        ("99*9*,@", "not-a-byte"),
        ("99*9*0g@", "out-of-bounds"),
        ("x@", "unknown-instruction"),
    ] {
        assert!(
            matches!(run(program, ""), Err(RunError::Program { kind: k, .. }) if k == kind),
            "{program}"
        );
    }
    let wide = "1".repeat(81);
    assert!(matches!(
        run(&wide, ""),
        Err(RunError::Program { kind: "too-large", .. })
    ));
}

#[test]
fn an_empty_stack_pops_zero_and_input_ends_with_minus_one() {
    assert_eq!(run(".~.@", "").unwrap(), b"0 -1 ");
}

#[test]
fn passes_the_port_conformance_suite() {
    let programs = Programs {
        halts: (b"\"olleh\",,,,,@", b"", b"hello"),
        loops: b"><",
        floods: b"1.",
    };
    assert_eq!(conformance::check(&Befunge, programs), []);
}
