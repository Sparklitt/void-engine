//! The repository README's quick example, as written there: a program prints, and one that never halts stops at its
//! budget with a typed error.

use void_befunge::Befunge;
use void_stage::{Budget, Interpreter, RunError};

#[test]
fn the_readme_example_runs_as_written() -> Result<(), RunError> {
    let ran = Befunge.run(br#""!dlrow ,olleh">:#,_@"#, b"", Budget::default())?;
    assert_eq!(ran.output, b"hello, world!");

    let spin = Befunge.run(b">", b"", Budget::default());
    assert!(matches!(spin, Err(RunError::StepBudget { .. })));
    Ok(())
}
