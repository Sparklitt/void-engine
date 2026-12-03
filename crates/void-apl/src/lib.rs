//! APL (Kenneth E. Iverson, 1966; ISO 13751 and APL2): functions of arrays, read right to left. This is the part our
//! program and the published examples use, printing what GNU APL 1.9 prints in script mode: integers and characters,
//! arrays of any rank (printed up to rank 2), nesting by strands, ⎕IO 1, the scalar and structural primitives, the
//! operators `/ \ ¨ ∘. .`, dfns with `⍺ ⍵ ∇`, assignment, indexing, `⎕←`, `⎕PW` and `⎕UCS`. GNU APL refuses dfn
//! guards in a script, so this does too. Where integers cannot follow APL (a division with a remainder, an overflow)
//! or the result would not be reproducible (`?`), it refuses with a typed error (E40); a printed line
//! wider than `⎕PW` is refused rather than wrapped. Every application and dfn call is a step (E01). Pure.

#![expect(
    clippy::many_single_char_names,
    reason = "APL's own names: a and w for its arguments ⍺ and ⍵, f g h for functions"
)]

mod apply;
mod array;
mod constants;
mod eval;
mod lex;
mod prims;
mod units;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// The APL interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Apl;

impl Interpreter for Apl {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let src = std::str::from_utf8(program).map_err(|e| lex::at_error("utf-8", e.valid_up_to()))?;
        let toks = lex::tokens(src)?;
        let mut m = eval::Machine::new(Meter::new(budget));
        m.program(&toks)?;
        Ok(m.meter.finish())
    }
}

/// A run-time error, located later by the statement that raised it.
fn fault(kind: &'static str) -> RunError {
    RunError::Program { kind, at: None }
}
