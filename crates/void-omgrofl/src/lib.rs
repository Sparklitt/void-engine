//! Omgrofl (Juraj Borza, 2006) as the Java interpreter of `OlegSmelov/omgrofl-interpreter` (MIT, commit 6c62162)
//! reads and runs it: one statement per line, keywords in any case, variables `lol`, `lool`, ... holding integers,
//! numbers 0 to 255 in the source, `wtf ... brb` conditions, `rtfm ... brb` and `4 x iz a 2 b ... brb` loops left by
//! `tldr`, `rofl` printing a byte, `stfw` reading one (255 at the end of the input), a deque (`n00b`, `l33t`,
//! `haxor`, 0 when empty), `stfu` ending the run, `w00t` comment lines, `afk` sleeping (here: a step).
//!
//! What the reference refuses is refused before the run (a second statement or a comment after a statement on one
//! line, an unknown word, a misplaced `brb` or `tldr`, a number outside 0 to 255), and so is a byte it reads another
//! way (anything but printable ASCII, tab and line feed). While running, reading an unset variable is refused as the
//! reference does; printing a value outside a byte and sleeping a negative time, which a `4` loop's variable can
//! reach and the reference prints as `?` or fails on, are refused too (E90). Every statement and loop turn is a step
//! (E01), printing goes through the meter (E02). Pure.

mod constants;
use crate::constants::NEST_DEPTH;

mod parse;
mod run;
mod words;

use void_stage::{Budget, Interpreter, Ran, RunError};

fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}

/// The Omgrofl interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Omgrofl;

impl Interpreter for Omgrofl {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let program = parse::program(program)?;
        run::run(&program, input, budget)
    }
}
