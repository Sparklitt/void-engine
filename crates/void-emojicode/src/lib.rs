//! Emojicode (Theo Weidmann), a subset of version 1.0 beta 2 as its documentation defines it: the 🏁 block, 😀
//! printing a string and a line feed, string literals with `❌` escapes and `🧲` interpolation of a name or an
//! integer, integers, 👍 and 👎, 🍿 list literals 🍆, `➡` bindings (frozen, 🖍🆕 declared, 🖍 rebound), 🔂 over a
//! list and 🔁 while a boolean holds, 💭 comments. Types are checked before anything runs, as the compiler checks
//! them. Everything else of the language (classes, methods, ↪ conditions, operators, packages) is refused as
//! `unsupported`, never guessed (E71). The source must be UTF-8 in NFC (E19). Every statement and loop turn is a step,
//! and every string byte built another (E01); a string past the output budget stops the run (E02). Pure.

mod lex;
mod parse;
mod run;

use void_stage::{Budget, Interpreter, Ran, RunError};

/// The Emojicode interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Emojicode;

impl Interpreter for Emojicode {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let src = std::str::from_utf8(program).map_err(|e| lex::error("encoding", e.valid_up_to()))?;
        void_stage::nfc::check(src).map_err(|at| lex::error("not-nfc", at))?;
        let body = parse::program(lex::tokens(src)?, src.len())?;
        run::run(&body, budget)
    }
}
