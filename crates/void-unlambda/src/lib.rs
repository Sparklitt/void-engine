//! Unlambda 2.0 (David Madore, 1999) as the Haskell interpreter in nixpkgs (`haskellPackages.unlambda` 0.1.4.2) reads
//! and runs it: `` ` `` application, `s k i v d c e`, `.x` and `r` print, `@ ?x |` read the input, `#` comments.
//! `d` delays its operand unevaluated until the promise is applied; `c` captures the continuation; `e` ends the
//! program. Builtins are lower case only, as the reference reads them. The reference ignores what follows the
//! program's one expression; that is refused (`trailing`), as are a non-ASCII byte after `.` or `?` and input that is
//! not ASCII (E72). Every application is a step (E01), printing goes through the meter (E02). Pure.

mod parse;
mod run;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The Unlambda interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unlambda;

impl Interpreter for Unlambda {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        if let Some(at) = input.iter().position(|b| !b.is_ascii()) {
            return Err(RunError::Program {
                kind: "input",
                at: Some(at),
            });
        }
        let mut m = run::Machine::new();
        let root = parse::program(program, &mut m)?;
        m.run(root, input, budget)
    }
}
