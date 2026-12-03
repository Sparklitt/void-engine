//! The meter and the conformance suite, proven on a toy language: each byte of the program is one instruction,
//! `p` prints the input, `!` prints a byte, `@` jumps back to the start; the run halts after the last byte.

use void_stage::conformance::{self, Failure, Programs};
use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

struct Toy {
    /// Counts no steps and ends at the first `@`, to prove the suite notices.
    skip_steps: bool,
}

impl Interpreter for Toy {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let mut meter = Meter::new(budget);
        let mut pc = 0;
        while let Some(&op) = program.get(pc) {
            if !self.skip_steps {
                meter.step()?;
            }
            pc += 1;
            match op {
                b'p' => meter.emit(input)?,
                b'!' => meter.emit(b"!")?,
                b'@' if self.skip_steps => return Ok(meter.finish()),
                b'@' => pc = 0,
                _ => {
                    return Err(RunError::Program {
                        kind: "unknown-instruction",
                        at: Some(pc - 1),
                    });
                }
            }
        }
        Ok(meter.finish())
    }
}

const PROGRAMS: Programs<'static> = Programs {
    halts: (b"p!", b"void", b"void!"),
    loops: b"@",
    floods: b"!@",
};

#[test]
fn a_conformant_interpreter_passes() {
    assert_eq!(conformance::check(&Toy { skip_steps: false }, PROGRAMS), []);
}

/// Without the meter's steps the toy ends both looping programs early instead of being stopped: E01 and E02 fail.
#[test]
fn an_interpreter_that_ends_loops_early_fails_e01_and_e02() {
    assert_eq!(
        conformance::check(&Toy { skip_steps: true }, PROGRAMS),
        [Failure::StepBudget, Failure::OutputBudget]
    );
}

#[test]
fn output_stops_exactly_at_the_budget() {
    let mut meter = Meter::new(Budget {
        steps: 10,
        output_bytes: 3,
    });
    assert_eq!(meter.emit(b"abc"), Ok(()));
    assert_eq!(meter.emit(b"d"), Err(RunError::OutputBudget { bytes: 3 }));
    assert_eq!(meter.finish().output, b"abc");
}

#[test]
fn steps_stop_exactly_at_the_budget() {
    let mut meter = Meter::new(Budget {
        steps: 2,
        output_bytes: 0,
    });
    assert_eq!((meter.step(), meter.step()), (Ok(()), Ok(())));
    assert_eq!(meter.step(), Err(RunError::StepBudget { steps: 2 }));
    assert_eq!(meter.steps(), 2);
}

#[test]
fn errors_name_positions() {
    let r = Toy { skip_steps: false }.run(b"!x", b"", Budget::default());
    assert_eq!(
        r,
        Err(RunError::Program {
            kind: "unknown-instruction",
            at: Some(1)
        })
    );
}

#[test]
fn the_default_budget_is_the_constants() {
    assert_eq!(
        Budget::default(),
        Budget {
            steps: void_stage::constants::INTERPRETER_STEPS,
            output_bytes: void_stage::constants::INTERPRETER_OUTPUT_BYTES
        }
    );
}
