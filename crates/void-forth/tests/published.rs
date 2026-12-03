//! Forth programs from the language's published examples, with the output their sources give: the Wikipedia page
//! on Forth, Leo Brodie's *Starting Forth* (chapter 1), Rosetta Code's tasks (factorial, GCD, `FizzBuzz`) and the
//! standard's `+LOOP` rule. gforth prints the same bytes. Then the refusals and the port's conformance suite.

use void_forth::Forth;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str) -> Result<String, RunError> {
    Forth
        .run(program.as_bytes(), b"", Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

#[test]
fn hello_world_wikipedia() {
    let program = ": HELLO  ( -- )  CR .\" Hello, World!\" ;\nHELLO";
    assert_eq!(run(program).unwrap(), "\nHello, World!");
}

#[test]
fn arithmetic_wikipedia() {
    assert_eq!(run("25 10 * 50 + CR .").unwrap(), "\n300 ");
}

#[test]
fn floor5_wikipedia() {
    let def = ": FLOOR5 ( n -- n' )   DUP 6 < IF DROP 5 ELSE 1 - THEN ;\n";
    assert_eq!(run(&format!("{def}1 FLOOR5 . 8 FLOOR5 .")).unwrap(), "5 7 ");
}

#[test]
fn the_letter_f_starting_forth() {
    let program = "\
: STAR  42 EMIT ;
: STARS   0 DO  STAR  LOOP ;
: MARGIN  CR 30 SPACES ;
: BLIP   MARGIN STAR ;
: BAR   MARGIN 5 STARS ;
: F   BAR BLIP BAR BLIP BLIP  CR ;
F";
    let margin = format!("\n{}", " ".repeat(30));
    let expected = format!("{margin}*****{margin}*{margin}*****{margin}*{margin}*\n");
    assert_eq!(run(program).unwrap(), expected);
}

#[test]
fn factorial_rosetta_code() {
    let program = ": fac ( n -- n! ) 1 swap 1+ 1 ?do i * loop ;\n10 fac . 0 fac .";
    assert_eq!(run(program).unwrap(), "3628800 1 ");
}

#[test]
fn gcd_rosetta_code() {
    let program = ": gcd ( a b -- n ) begin dup while tuck mod repeat drop ;\n48 18 gcd .";
    assert_eq!(run(program).unwrap(), "6 ");
}

#[test]
fn fizzbuzz_rosetta_code() {
    let program = "\
: fizz? ( n -- f ) 3 mod 0= dup if .\" Fizz\" then ;
: buzz? ( n -- f ) 5 mod 0= dup if .\" Buzz\" then ;
: fizzbuzz ( n -- ) dup fizz? over buzz? or if drop else 0 .r then cr ;
: main 16 1 do i fizzbuzz loop ;
main";
    let expected = "1\n2\nFizz\n4\nBuzz\nFizz\n7\n8\nFizz\nBuzz\n11\nFizz\n13\n14\nFizzBuzz\n";
    assert_eq!(run(program).unwrap(), expected);
}

#[test]
fn recursion_and_exit() {
    let program = ": fib ( n -- fib ) dup 2 < if exit then 1- dup recurse swap 1- recurse + ;\n10 fib .";
    assert_eq!(run(program).unwrap(), "55 ");
}

#[test]
fn plus_loop_counts_down_across_the_limit() {
    assert_eq!(run(": down 0 10 do i . -2 +loop ;\ndown").unwrap(), "10 8 6 4 2 0 ");
}

#[test]
fn leave_ends_the_loop() {
    let program = ": first-over ( n -- ) 10 0 do i dup . over > if leave then loop drop ;\n3 first-over";
    assert_eq!(run(program).unwrap(), "0 1 2 3 4 ");
}

#[test]
fn data_space_variables_create_and_strings() {
    let program = "variable x 5 x ! 3 x +! x @ .\n\
                   create primes 2 , 3 , 5 ,  primes 2 cells + @ .\n\
                   s\" cairn\" type  char z emit  7 ' dup execute . . \\ a comment\n( another ) 1 bye 2 .";
    assert_eq!(run(program).unwrap(), "8 5 cairnz7 7 ");
}

/// E36 and the rest of what the standard leaves open or forbids: a typed error at the word's offset.
#[test]
fn what_the_standard_leaves_open_is_refused() {
    for (program, kind, at) in [
        ("-7 2 /", "division-sign", 5),
        ("7 -2 mod", "division-sign", 5),
        ("1 0 /", "division-by-zero", 4),
        ("1 frobnicate", "undefined-word", 2),
        ("99999999999999999999", "number-range", 0),
        ("drop", "stack-underflow", 0),
        ("256 emit", "emit-range", 4),
        ("char \u{e9}", "char-range", 0),
        (": x [char] \u{e9} ;", "char-range", 4),
        ("5 @", "memory-range", 2),
        ("1 if", "compile-only", 2),
        ("1 >r", "compile-only", 2),
        (": x constant ;", "interpret-only", 4),
        (": x then ;", "control-structure", 4),
        (": x if ;", "control-structure", 7),
        (".\" open", "unterminated-text", 0),
        (": x 1", "unterminated-definition", 0),
        (": d 1 0 / ; d", "division-by-zero", 8),
    ] {
        assert_eq!(run(program), Err(RunError::Program { kind, at: Some(at) }), "{program}");
    }
}

#[test]
fn the_port_conformance_suite_passes() {
    let programs = Programs {
        halts: (b"1 2 + .", b"", b"3 "),
        loops: b": l begin again ; l",
        floods: b": f begin 42 emit again ; f",
    };
    assert_eq!(conformance::check(&Forth, programs), vec![]);
}
