//! Chicken (Torbjörn Söderstedt, 2002), as chickenpy 0.1.0 (Kieran Siek, MIT) reads and runs it: each line is one
//! instruction, the number of `chicken` words on it; a line of ten or more pushes that number minus ten. Memory is
//! one array: the array itself, the input, the code, an exit, then the stack. The output is the top of the stack
//! when the program reaches an exit.
//!
//! Where chickenpy and the original JavaScript implementation part, this interpreter refuses instead of picking one
//! (E70): a number past JavaScript's safe integers, `true` written as text or used as an index, a string compared
//! with a number or read as one, an opcode cell written as text, data below ten run as code, an index out of range
//! (chickenpy reads `""` or wraps, JavaScript reads `undefined`), and a character `BBQ` would make that HTML does not
//! read back as itself. `BBQ` pushes the character, as chickenpy does; the original pushes its HTML reference, which
//! the page shows as that same character. Every instruction is a step, and every byte a string operation writes is
//! another (E01); a string longer than the output budget stops the run (E02). Pure.

mod constants;
mod parse;
mod run;
mod value;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The Chicken interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chicken;

impl Interpreter for Chicken {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let program = parse::program(program)?;
        run::run(&program, input, budget)
    }
}
