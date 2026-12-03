//! The Malbolge programs published on the esolangs.org wiki (CC0): "Hello, world!" from "Hello world program in
//! esoteric languages (H-M)", the truth-machine from "Truth-machine" and the cat from "Malbolge". Then our own
//! programs (`tests/programs/`), one per instruction, and two our generator wrote. Every expected output is what
//! Ben Olmstead's `malbolge.c` (the reference) prints. Then what this
//! interpreter refuses where the reference refuses or has no defined behaviour (E80), and the port's conformance
//! suite.

use void_malbolge::Malbolge;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

const HELLO_WORLD: &[u8] =
    br"(=<`#9]~6ZY32Vw/.R,+Op(L,+k#Gh&}Cdz@aw=;zyKw%ut4Uqp0/mlejihtfrHcbaC2^W\>Z,XW)UTSL53\HGFjW";

const TRUTH_MACHINE: &[u8] = br#"(aONMLKJIHGFEDCBA@?>=<;:98765FD21dd!-,O*)y'&v5#"!DC|Qzf,*vutsrqpF!Clk|ih
gfed9(T&6KoOHZYXWVUTSRQPONM]KJIHGFEDCBA@?>=<;:9876"'~g|edybav_zyxwvotsrq
pSnPlOjibKfedcba`_XA??ZYRW:UTSLQ3ONMLK.IHGFE>CBA@?"=<;:38765432s0/.n,+*)
j!&%f{"!~}|_zyxZvYnsrqpRnmlkjML:f_^GF!
"#;

/// Does not stop at the end of the input: it prints byte 168 (59048, the end of input, in a byte) for ever.
const CAT: &[u8] = br#"(=BA#9"=<;:3y7x54-21q/p-,+*)"!h%B0/.
~P<
<:(8&
66#"!~}|{zyxwvu
gJ%
"#;

/// The words of memory (3^10).
const WORDS: usize = 59_049;

/// Two no-ops (`oo`): the run goes on into the filled memory, whose words are not printable, and spins there.
const SPINS: &[u8] = b"DC";

fn run(program: &[u8], input: &[u8]) -> Result<Vec<u8>, RunError> {
    Malbolge.run(program, input, Budget::default()).map(|r| r.output)
}

fn refused(program: &[u8], input: &[u8]) -> Option<(&'static str, Option<usize>)> {
    match run(program, input) {
        Err(RunError::Program { kind, at }) => Some((kind, at)),
        _ => None,
    }
}

#[test]
fn published() {
    assert_eq!(run(HELLO_WORLD, b"").unwrap(), b"Hello, world.");
    assert_eq!(run(TRUTH_MACHINE, b"0").unwrap(), b"0");
    let ones = Malbolge.run(
        TRUTH_MACHINE,
        b"1",
        Budget {
            steps: 10_000_000,
            output_bytes: 8,
        },
    );
    assert_eq!(ones, Err(RunError::OutputBudget { bytes: 8 }));
    let cat = Malbolge.run(
        CAT,
        b"ab",
        Budget {
            steps: 10_000_000,
            output_bytes: 4,
        },
    );
    assert_eq!(cat, Err(RunError::OutputBudget { bytes: 4 }));
}

macro_rules! reference {
    ($($test:ident: $name:literal, $input:expr),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_bytes!(concat!("programs/", $name, ".mb"));
            let output = include_bytes!(concat!("programs/", $name, ".out"));
            assert_eq!(run(program, $input).unwrap(), output);
        }
    )*};
}

reference! {
    // `/<` twice, then `v`: a byte read, then the end of the input (59048, printed as its low byte, 168).
    echo: "echo", include_bytes!("programs/echo.in"),
    // `j` moves D past the program into the filled memory, `*` rotates the word there, `<` prints it.
    rotate: "rotate", b"",
    // The same with `p`: the crazy operation of A and that word.
    crazy: "crazy", b"",
    // `i` jumps past a block never run; `*`, `p` and no-ops steer A to each byte, `<` prints it.
    hello: "hello", b"",
    // Every printable byte, space to tilde.
    printable: "printable", b"",
}

#[test]
fn refuses() {
    // The reference fills memory from the two words before: with fewer, it reads before its array.
    assert_eq!(refused(b"", b""), Some(("too-short", None)));
    assert_eq!(refused(b" D\n", b""), Some(("too-short", None)));
    // A byte outside `!` to `~` that is not white space: the reference stores it unchecked.
    assert_eq!(refused(b"D\x01C", b""), Some(("byte", Some(1))));
    assert_eq!(refused(b"DC\x7f", b""), Some(("byte", Some(2))));
    // A character that is no instruction at its place: the reference refuses it ("invalid character").
    assert_eq!(refused(b"D D", b""), Some(("instruction", Some(2))));
    // More words than memory: the reference refuses it ("input file too long").
    // The no-op at each place: `D`, `C`, ... down to `!`, then from `~`.
    let nops = br#"DCBA@?>=<;:9876543210/.-,+*)('&%$#"!~}|{zyxwvutsrqponmlkjihgfedcba`_^]\[ZYXWVUTSRQPONMLKJIHGFE"#;
    let long: Vec<u8> = (0..=WORDS).map(|i| nops[i % nops.len()]).collect();
    assert_eq!(refused(&long, b""), Some(("too-long", Some(WORDS))));
    // `*` at the start rotates its own word out of the printable characters, which the reference then enciphers
    // through a table it reads past.
    assert_eq!(refused(b"'P", b""), Some(("encipher-range", Some(0))));
    // The truth-machine reading the end of input does the same at its jump's target, a word of the filled memory.
    assert_eq!(
        refused(TRUTH_MACHINE, b"").map(|(kind, _)| kind),
        Some("encipher-range")
    );
}

#[test]
fn spins_until_the_budget() {
    let budget = Budget {
        steps: 1_000,
        output_bytes: 64,
    };
    assert_eq!(
        Malbolge.run(SPINS, b"", budget),
        Err(RunError::StepBudget { steps: 1_000 })
    );
}

#[test]
fn conformance() {
    let hello = include_bytes!("programs/hello.mb");
    let out = include_bytes!("programs/hello.out");
    let failed = conformance::check(
        &Malbolge,
        Programs {
            halts: (hello, b"", out),
            loops: SPINS,
            floods: CAT,
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
}
