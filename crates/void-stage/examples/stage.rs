//! A toy interpreter behind the port: it prints its program once per input byte, counting a step for each print.
//! `cargo run -p void-stage --example stage`.

use std::io::Write;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

struct Echo;

impl Interpreter for Echo {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let mut meter = Meter::new(budget);
        for _ in input {
            meter.step()?;
            meter.emit(program)?;
        }
        Ok(meter.finish())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = std::io::stdout();
    let ran = Echo.run(b"hi ", b"abc", Budget::default());
    writeln!(out, "{ran:?}")?;
    let tight = Budget {
        steps: 2,
        ..Budget::default()
    };
    writeln!(out, "{:?}", Echo.run(b"hi ", b"abc", tight))?;
    Ok(())
}
