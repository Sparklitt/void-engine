//! The checks every interpreter passes, run from its own tests with programs in its language.

use crate::{Budget, Interpreter, RunError};

/// Programs in the interpreter's language that exercise the port.
#[derive(Clone, Copy, Debug)]
pub struct Programs<'a> {
    /// A program that halts, its input, and the output it must print.
    pub halts: (&'a [u8], &'a [u8], &'a [u8]),
    /// A program that never halts and prints nothing.
    pub loops: &'a [u8],
    /// A program that never halts and prints without end.
    pub floods: &'a [u8],
}

/// A small budget, so the looping programs stop quickly.
const SMALL: Budget = Budget {
    steps: 10_000,
    output_bytes: 64,
};

/// A port check an interpreter failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The halting program printed other bytes than expected.
    Halts,
    /// A second run gave another result.
    Deterministic,
    /// A looping program was not stopped at the step budget (E01).
    StepBudget,
    /// A flooding program was not stopped at the output budget (E02).
    OutputBudget,
}

/// Runs every port check; returns each that failed (empty: conformant).
#[must_use]
pub fn check(interp: &dyn Interpreter, p: Programs<'_>) -> Vec<Failure> {
    let (program, input, expected) = p.halts;
    let mut failed = Vec::new();
    let first = interp.run(program, input, Budget::default());
    if first.as_ref().map(|r| r.output.as_slice()) != Ok(expected) {
        failed.push(Failure::Halts);
    }
    if interp.run(program, input, Budget::default()) != first {
        failed.push(Failure::Deterministic);
    }
    if interp.run(p.loops, b"", SMALL) != Err(RunError::StepBudget { steps: SMALL.steps }) {
        failed.push(Failure::StepBudget);
    }
    if interp.run(p.floods, b"", SMALL)
        != Err(RunError::OutputBudget {
            bytes: SMALL.output_bytes,
        })
    {
        failed.push(Failure::OutputBudget);
    }
    failed
}
