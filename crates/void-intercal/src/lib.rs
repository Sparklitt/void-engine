//! INTERCAL (Donald R. Woods and James M. Lyon, 1972), INTERCAL-72 as C-INTERCAL 0.34 compiles and runs it with
//! `-b` (no random compiler bug): statements with `DO`, `PLEASE` and `NOT`; 16- and 32-bit scalars and arrays;
//! mingle, select and the unary logical operators; `NEXT`, `RESUME`, `FORGET`, `STASH`, `RETRIEVE`, `IGNORE`,
//! `REMEMBER`, `ABSTAIN` and `REINSTATE` by label and by gerund, `COME FROM` a label, `WRITE IN` (digits spelled in
//! English, or the Turing Text Model), `READ OUT` (butchered Roman numerals, or the Turing Text Model), `GIVE UP`.
//! Text that is no statement is a comment unless it runs (E000), and Miss Manners refuses a program too rude or too
//! polite (E079, E099), both as C-INTERCAL does.
//!
//! Refused with a typed error (E51): a `%` chance (random, so not reproducible), the system library (C-INTERCAL appends
//! its INTERCAL source; this has none), C-INTERCAL's extensions beyond `COME FROM (label)`, and each of
//! C-INTERCAL's own errors, at the byte offset of the statement. Every statement reached is a step (E01). Pure.

mod ast;
mod constants;
mod expr;
mod lex;
mod ops;
mod parse;
mod run;
mod store;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The INTERCAL interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Intercal;

impl Interpreter for Intercal {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let refuse = |(kind, at)| RunError::Program { kind, at: Some(at) };
        let toks = lex::tokens(program).map_err(refuse)?;
        let statements = parse::program(&toks).map_err(refuse)?;
        run::Machine::new(&statements, input, budget).run()
    }
}
