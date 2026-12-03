//! Piet (David Morgan-Mar, 2001): a program is an image whose colour blocks the pointer walks; the change of hue and
//! lightness from one block to the next is the command, and a block's size in codels is its number. This is the
//! specification at <https://www.dangermouse.net/esoteric/piet.html>, one pixel per codel, read from PNG bytes
//! (decoding is pure: no file is opened). It follows the specification's recommendations: a command the stack
//! cannot serve, a division by zero, a roll deeper than the stack and an `in` past the input are ignored. Where it
//! leaves a choice open, it refuses with a typed error rather than guess (E38): a colour outside the twenty, integer
//! division with a negative operand, an overflow, an `out(char)` of a value that is no byte. Every attempt to leave
//! a block and every codel slid across is a step (E01). Pure.

mod blocks;
mod constants;
mod image;
mod walk;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// The Piet interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Piet;

impl Interpreter for Piet {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let grid = image::decode(program)?;
        let blocks = blocks::Blocks::find(&grid);
        let mut meter = Meter::new(budget);
        walk::Walk::new(&grid, &blocks, input).run(&mut meter)?;
        Ok(meter.finish())
    }
}

/// A run-time error of kind `kind`, with no position.
fn fault(kind: &'static str) -> RunError {
    RunError::Program { kind, at: None }
}
