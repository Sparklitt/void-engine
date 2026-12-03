//! LOLCODE (Adam Lindsay, 2007), as lci 0.11.2 (Justin Meza's reference interpreter, the 1.3 dialect: `HOW IZ I`,
//! `I IZ … MKAY`) reads and runs it: variables, YARN escapes and `:{var}` interpolation, casts, arithmetic, logic,
//! `O RLY?`, `WTF?`, loops with `UPPIN`, `NERFIN`, `TIL`, `WILE` or a function, functions, `VISIBLE` and `GIMMEH`.
//!
//! What lci leaves to C's undefined or surprising behaviour is refused rather than guessed (E60): NUMBARs (no floats
//! here), arrays and `SRS`, `I DUZ` (a shell command), `CAN HAS`, reading `IT` as a value (lci frees it after one
//! read), code points in strings, an overflow, a NUMBR read as a TROOF where lci truncates or mixes its bits, and a
//! YARN that is not a plain decimal read as a NUMBR. Every step is metered (E01). Pure: program and input are bytes.

mod constants;
use crate::constants::{BOM, NEST_DEPTH};

mod ast;
mod eval;
mod expr;
mod lex;
mod parse;
mod token;
mod value;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// The LOLCODE interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lolcode;

impl Interpreter for Lolcode {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let src = prepare(program)?;
        let lexemes = lex::lexemes(&src)?;
        let tokens = token::tokens(&lexemes)?;
        let prog = parse::program(&tokens)?;
        let mut m = eval::Machine::new(&prog, input, Meter::new(budget));
        m.run()?;
        Ok(m.meter.finish())
    }
}

/// What lci's `main` does to a file before scanning it: a `#!` line becomes blanks. A NUL (lci stops reading
/// there) and a byte order mark (lci prints it) are refused.
fn prepare(program: &[u8]) -> Result<Vec<u8>, RunError> {
    if let Some(at) = program.iter().position(|&b| b == 0) {
        return Err(lex::error("nul", at));
    }
    if BOM.iter().enumerate().any(|(i, b)| program.get(i) == Some(b)) {
        return Err(lex::error("byte-order-mark", 0));
    }
    let mut src = program.to_vec();
    if src.starts_with(b"#!") {
        let end = src
            .iter()
            .position(|&b| b == b'\n' || b == b'\r')
            .ok_or_else(|| lex::error("hash-bang", 0))?;
        src[..end].fill(b' ');
    }
    Ok(src)
}
