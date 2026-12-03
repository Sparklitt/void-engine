//! Forth (Charles H. Moore, 1970; the Forth-2012 standard): words separated by spaces act on a stack of cells, and
//! `:` defines new words from old ones. This is the part of the core word set our programs and the published
//! examples use, with 64-bit cells as gforth has them on amd64; names are case-insensitive, numbers are decimal.
//! Where the standard leaves a choice open, it refuses with a typed error rather than guess: division or
//! remainder with a negative operand (floored or symmetric, E36), by zero, a memory access outside data space, an
//! `emit` of a value that is no byte, a `char` that is not ASCII, a word used in the wrong state. Programs read no input (`key` is no word
//! here). Every word interpreted and every compiled instruction run is a step (E01). Pure.

mod constants;
use crate::constants::{CELL_BYTES, MEMORY_BYTES, STACK_CELLS};

mod compile;
mod inner;
mod outer;
mod prims;
mod words;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The Forth interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Forth;

impl Interpreter for Forth {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        outer::run(program, budget)
    }
}

/// A run-time error of kind `kind`, located later by the word or instruction that raised it.
fn fault(kind: &'static str) -> RunError {
    RunError::Program { kind, at: None }
}
