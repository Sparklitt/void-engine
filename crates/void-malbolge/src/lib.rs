//! Malbolge (Ben Olmstead, 1998) as his reference interpreter, `malbolge.c`, loads and runs it: 59049 ten-trit
//! words, the program's characters then the crazy operation of the two words before, three registers, an
//! instruction decoded from its word plus its address, every instruction run enciphered, `<` printing the low byte
//! of `A`, `/` reading a byte or 59048 at the end of the input.
//!
//! Where `malbolge.c` has no defined behaviour, this interpreter refuses (E80): a program of fewer than two words
//! (the fill reads before the array), a byte outside the printable characters (stored unchecked), and a word to
//! encipher outside them (it reads past its table). A word to run outside them spins as it does there, and every
//! turn and instruction is a step (E01); output past the budget stops the run (E02). Pure: program and input are
//! bytes.

mod constants;
use crate::constants::{ALL_TWOS, CHARACTERS, CRAZY, FIRST, LAST, PAIR, PAIRS, TOP_TRIT, TRIT, WORDS};
use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// Decodes `(word - 33 + address) % 94` into an instruction (`malbolge.c`'s `xlat1`).
const DECODE: &[u8; CHARACTERS] =
    b"+b(29e*j1VMEKLyC})8&m#~W>qxdRp0wkrUo[D7,XTcA\"lI.v%{gJh4G\\-=O@5`_3i<?Z';FNQuY]szf$!BS/|t:Pn6^Ha";
/// Enciphers a word just run (`malbolge.c`'s `xlat2`), indexed by the word minus 33.
const ENCIPHER: &[u8; CHARACTERS] =
    b"5z]&gqtyfr$(we4{WP)H-Zn,[%\\3dL+Q;>U!pJS72FhOA1CB6v^=I_0/8|jsb9m<.TVac`uY*MK'X~xDl}REokN:#?G\"i@";
/// The instructions a program may hold, decoded.
const INSTRUCTIONS: &[u8] = b"ji*p</vo";

/// The Malbolge interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Malbolge;

impl Interpreter for Malbolge {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let (mut mem, offsets) = load(program)?;
        let mut meter = Meter::new(budget);
        let at = |cell: usize| offsets.get(cell).copied();
        let mut input = input.iter();
        let (mut a, mut c, mut d) = (0_u16, 0_usize, 0_usize);
        loop {
            meter.step()?;
            // The reference spins on a word outside the printable characters, changing nothing: each turn is a step.
            let Some(word) = printable(mem[c]) else {
                continue;
            };
            match DECODE[(word + c) % CHARACTERS] {
                b'j' => d = usize::from(mem[d]),
                b'i' => c = usize::from(mem[d]),
                b'*' => {
                    a = mem[d] / TRIT + mem[d] % TRIT * TOP_TRIT;
                    mem[d] = a;
                }
                b'p' => {
                    a = crazy(a, mem[d]);
                    mem[d] = a;
                }
                b'<' => meter.emit(&[a.to_le_bytes()[0]])?,
                b'/' => a = input.next().map_or(ALL_TWOS, |&b| u16::from(b)),
                b'v' => return Ok(meter.finish()),
                _ => {}
            }
            let word = printable(mem[c]).ok_or(RunError::Program {
                kind: "encipher-range",
                at: at(c),
            })?;
            mem[c] = u16::from(ENCIPHER[word]);
            c = (c + 1) % WORDS;
            d = (d + 1) % WORDS;
        }
    }
}

/// The index of a printable word into the tables, or `None`.
fn printable(word: u16) -> Option<usize> {
    (FIRST..=LAST).contains(&word).then(|| usize::from(word - FIRST))
}

/// Memory as `malbolge.c` loads it, and the byte offset of each word the program wrote.
fn load(program: &[u8]) -> Result<(Vec<u16>, Vec<usize>), RunError> {
    let mut mem = Vec::with_capacity(WORDS);
    let mut offsets = Vec::new();
    // C's `isspace` in the "C" locale: space, tab, line feed, vertical tab, form feed, carriage return.
    for (at, &b) in program
        .iter()
        .enumerate()
        .filter(|(_, b)| !matches!(b, b' ' | b'\t'..=b'\r'))
    {
        let refuse = |kind| RunError::Program { kind, at: Some(at) };
        let word = printable(u16::from(b)).ok_or(refuse("byte"))?;
        if !INSTRUCTIONS.contains(&DECODE[(word + mem.len()) % CHARACTERS]) {
            return Err(refuse("instruction"));
        }
        if mem.len() == WORDS {
            return Err(refuse("too-long"));
        }
        mem.push(u16::from(b));
        offsets.push(at);
    }
    if mem.len() < 2 {
        return Err(RunError::Program {
            kind: "too-short",
            at: None,
        });
    }
    while mem.len() < WORDS {
        let n = mem.len();
        mem.push(crazy(mem[n - 1], mem[n - 2]));
    }
    Ok((mem, offsets))
}

/// The crazy operation (`malbolge.c`'s `op(x, y)`), pair of trits by pair of trits.
fn crazy(x: u16, y: u16) -> u16 {
    PAIRS
        .iter()
        .map(|&p| CRAZY[usize::from(y / p % PAIR)][usize::from(x / p % PAIR)] * p)
        .sum()
}
