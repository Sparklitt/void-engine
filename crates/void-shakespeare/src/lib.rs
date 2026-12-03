//! The Shakespeare Programming Language (Karl Hasselström and Jon Åslund, 2001), as shakespearelang 1.0.0 (the
//! maintained reference, on `PyPI`) reads and runs it: a play declares characters, each holding an integer and a
//! stack; two on stage talk, and what one says sets, prints, reads, pushes or pops the other. Questions set one
//! global truth that `If so` and `If not` test; `Let us return to scene II` jumps within the act.
//!
//! Integers are 64-bit here, the reference's are unbounded: an overflow is refused (`overflow`). The reference
//! divides and takes square roots in floating point; past 2^53 (2^52 for a root) its answer is not the exact one,
//! so those are refused too (`inexact`). Every event run is a step (E01). Pure: the program and input are bytes.

mod ast;
mod constants;
mod parse;
mod run;
mod words;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The Shakespeare interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shakespeare;

impl Interpreter for Shakespeare {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let text = std::str::from_utf8(program).map_err(|e| RunError::Program {
            kind: "not-utf8",
            at: Some(e.valid_up_to()),
        })?;
        let play = parse::play(text).map_err(|at| RunError::Program {
            kind: "parse",
            at: Some(at),
        })?;
        let input = std::str::from_utf8(input).map_err(|e| RunError::Program {
            kind: "input-not-utf8",
            at: Some(e.valid_up_to()),
        })?;
        run::perform(&play, input, budget)
    }
}
