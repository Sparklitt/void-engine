//! `ArnoldC` (Lauri Hartikka, 2013) as its compiler, the jar of `ArnoldC` 62509d2, compiles and the JVM runs it:
//! methods with arguments and values, 32-bit integers that wrap, `TALK TO THE HAND` with a number or a string,
//! assignments that apply arithmetic and logic left to right, `BECAUSE I'M GOING TO SAY PLEASE`, `STICK AROUND`,
//! one read of a number.
//!
//! What the jar refuses, and what it compiles into a class the JVM will not load, is refused before a run (E62):
//! the checks live in `check`. A number outside 16 bits, which the jar cuts silently, is refused (E63). Every step
//! is metered (E01). Pure: program and input are bytes.

mod constants;
use crate::constants::{NEST_DEPTH, PROGRAM_BYTES, RUN_DEPTH};

mod ast;
mod check;
mod parse;
mod run;
mod words;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// The `ArnoldC` interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arnoldc;

impl Interpreter for Arnoldc {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        if program.len() > PROGRAM_BYTES {
            return Err(error("program-size", PROGRAM_BYTES));
        }
        // The jar reads its source in the platform's charset and prints in the terminal's: only ASCII is the same
        // bytes everywhere.
        if let Some(at) = program.iter().position(|b| !b.is_ascii()) {
            return Err(error("code-point", at));
        }
        let mut prog = parse::program(program)?;
        let main = check::program(&mut prog)?;
        let mut m = run::Machine::new(&prog, input, Meter::new(budget));
        m.run(main)?;
        Ok(m.meter.finish())
    }
}

fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}
