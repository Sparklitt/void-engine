//! Step and output accounting, shared by every interpreter.

use crate::RunError;

/// The limits of one run; [`crate::constants`] holds the defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Steps before the run stops (E01).
    pub steps: u64,
    /// Output bytes before the run stops (E02).
    pub output_bytes: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            steps: crate::constants::INTERPRETER_STEPS,
            output_bytes: crate::constants::INTERPRETER_OUTPUT_BYTES,
        }
    }
}

/// Counts a run's steps and collects its output within a [`Budget`].
#[derive(Debug)]
pub struct Meter {
    budget: Budget,
    steps: u64,
    out: Vec<u8>,
}

impl Meter {
    /// A meter with nothing counted yet.
    #[must_use]
    pub fn new(budget: Budget) -> Self {
        Self {
            budget,
            steps: 0,
            out: Vec::new(),
        }
    }

    /// Counts one step.
    ///
    /// # Errors
    /// [`RunError::StepBudget`] once the budget's steps are used up.
    pub fn step(&mut self) -> Result<(), RunError> {
        if self.steps >= self.budget.steps {
            return Err(RunError::StepBudget {
                steps: self.budget.steps,
            });
        }
        self.steps += 1;
        Ok(())
    }

    /// Appends output.
    ///
    /// # Errors
    /// [`RunError::OutputBudget`] when the output would go over the budget; nothing is appended then.
    pub fn emit(&mut self, bytes: &[u8]) -> Result<(), RunError> {
        let total = u64::try_from(self.out.len() + bytes.len()).unwrap_or(u64::MAX);
        if total > self.budget.output_bytes {
            return Err(RunError::OutputBudget {
                bytes: self.budget.output_bytes,
            });
        }
        self.out.extend_from_slice(bytes);
        Ok(())
    }

    /// The steps counted so far: what a site may report as work performed.
    #[must_use]
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// The output and the steps it took, once the program has halted.
    #[must_use]
    pub fn finish(self) -> Ran {
        Ran {
            output: self.out,
            steps: self.steps,
        }
    }
}

/// A run that halted: what it printed and the steps it took (a site may report them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The bytes printed.
    pub output: Vec<u8>,
    /// The steps counted.
    pub steps: u64,
}
