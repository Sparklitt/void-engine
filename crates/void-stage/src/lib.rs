//! The port every interpreter implements: a program, its input and a budget in; output
//! bytes or a typed error out. Pure: the build tool reads the files and passes the bytes.
//!
//! An interpreter counts its work through a [`Meter`], so every one stops the same way at the same limits (edge cases
//! E01, E02), and proves it with [`conformance::check`].

pub mod conformance;
pub mod constants;
mod meter;
pub mod nfc;

pub use meter::{Budget, Meter, Ran};

/// Why a run produced no output. Errors name positions and counts, never program text (it may be anything).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// The program had not halted after the step budget (E01).
    StepBudget {
        /// The budget it used up.
        steps: u64,
    },
    /// The program printed more than the output budget (E02).
    OutputBudget {
        /// The budget it went over.
        bytes: u64,
    },
    /// The program is not valid in the language, or failed while running.
    Program {
        /// What went wrong, in the interpreter's own terms (an id, never program text).
        kind: &'static str,
        /// Byte offset in the program, when it has one.
        at: Option<usize>,
    },
}

/// One language's interpreter.
pub trait Interpreter {
    /// Runs `program` on `input` within `budget`. The same arguments always give the same result.
    ///
    /// # Errors
    /// [`RunError`] when the program is invalid, fails, or goes over a budget.
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError>;
}
