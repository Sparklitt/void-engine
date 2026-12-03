//! APL programs from published examples, each with the bytes GNU APL 1.9 prints for it in script mode
//! (`samples/<name>.out`, less the line `)OFF` adds): Wikipedia's APL article (hello, primes), the APL Wiki and
//! Rosetta Code (sums and products, tables, average, encode and decode), and one line per primitive we use. Then
//! the refusals and the port's conformance suite.

use void_apl::Apl;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str) -> Result<String, RunError> {
    Apl.run(program.as_bytes(), b"", Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn kind(program: &str) -> Option<&'static str> {
    match run(program) {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

macro_rules! published {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_str!(concat!("samples/", $name, ".apl"));
            let expected = include_str!(concat!("samples/", $name, ".out"));
            assert_eq!(run(program).unwrap(), expected);
        }
    )*};
}

published! {
    hello_world: "hello",
    primes: "primes",
    sum_and_product: "sum_product",
    tables: "tables",
    average: "average",
    encode_and_decode: "encode",
    primitives: "misc",
}

#[test]
fn refuses_what_integers_cannot_hold() {
    assert_eq!(kind("7÷2"), Some("inexact-division"));
    assert_eq!(kind("÷2"), Some("inexact-division"));
    assert_eq!(kind("1÷0"), Some("division-by-zero"));
    assert_eq!(kind("2*¯1"), Some("inexact-division"));
    assert_eq!(kind("2*64"), Some("overflow"));
    assert_eq!(kind("1.5"), Some("not-an-integer"));
    assert_eq!(kind("?6"), Some("random"));
}

#[test]
fn refuses_what_it_cannot_print_as_gnu_apl() {
    assert_eq!(kind("'ab' 'c'"), Some("display"));
    assert_eq!(kind("2 2 2⍴1"), Some("display"));
    assert_eq!(kind("100⍴'x'"), Some("print-width"));
    assert_eq!(run("⎕PW←200\n100⍴'x'").unwrap(), format!("{}\n", "x".repeat(100)));
}

#[test]
fn errors_name_the_statement() {
    assert_eq!(
        run("1\nnope"),
        Err(RunError::Program {
            kind: "value-error",
            at: Some(2)
        })
    );
    assert_eq!(kind("{⍵=0:1 ⋄ 2}5"), Some("guard"));
    assert_eq!(kind("⍳2000000"), Some("array-size"));
    assert_eq!(kind("f←{1+f ⍵}\nf 1"), Some("depth"));
    let deep = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(run(&deep(127)).unwrap(), "1\n");
    assert_eq!(kind(&deep(128)), Some("depth"));
}

#[test]
fn conformance() {
    let programs = Programs {
        halts: ("⎕←'ok'".as_bytes(), b"", b"ok\n"),
        loops: "{∇⍵}0".as_bytes(),
        floods: "{⎕←'x' ⋄ ∇⍵}0".as_bytes(),
    };
    assert_eq!(conformance::check(&Apl, programs), []);
}
