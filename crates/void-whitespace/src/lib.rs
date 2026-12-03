//! Whitespace (Edwin Brady and Chris Morris, 2003), version 0.3 as its authors' interpreter (`wspace`, Haskell)
//! reads and runs it: only space, tab and line feed are tokens, every other byte is a comment. A program is a list
//! of instructions over a stack of integers, a heap and a call stack; numbers are a sign then binary digits, labels
//! a run of spaces and tabs, each ended by a line feed. A number with no digits is 0 and a label may be empty, as in
//! `wspace`; the first of two equal labels is the one jumped to.
//!
//! Integers are 64-bit here, `wspace`'s are unbounded: an overflow is refused (`overflow`). Division and modulo
//! floor, as Haskell's `div` and `mod` do. What `wspace` leaves to a crash is refused with a typed error naming the
//! instruction's byte offset: an empty stack, a heap address never stored to, a jump to no label, a character code
//! that is no character, the end of the input, running off the end. Every instruction run is a step (E01). Pure.

mod parse;
mod run;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The Whitespace interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Whitespace;

impl Interpreter for Whitespace {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let program = parse::program(program)?;
        run::run(&program, input, budget)
    }
}
