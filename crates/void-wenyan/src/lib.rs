//! Wenyan (Lingdong Huang, 2019): a programming language in the grammar of classical Chinese. This is the part our
//! program and the language's published examples use, printing what `@wenyan/cli` 0.3.4 prints by default (numbers
//! as Chinese numerals, `陽` and `陰`): declaring and naming values (`吾有`, `有`, `名之曰`), `書之`, `噫`, `昔之…者今…是矣`,
//! arithmetic (`加減乘除`, `所餘幾何`), `變`, `夫` with `之長`, `之`, `中有陽乎` and `中無陰乎`, `若` with `或若` and
//! `若非`, the loops `為是…遍`, `恆為是` and `凡…中之`, `乃止`, `乃止是遍`, functions (`吾有一術`, `施`, `乃得`),
//! lists (`充`, `銜`) and comments. Numbers are 64-bit integers: a division that leaves a fraction (JavaScript would
//! keep it) is refused, as is a remainder with a negative operand. Lists are values, copied when named. A source
//! must be NFC (E19). Every statement, loop turn and call is a step (E01). Programs read no input. Pure.

mod ast;
mod constants;
mod eval;
mod lex;
mod numeral;
mod parse;
mod value;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// The Wenyan interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wenyan;

impl Interpreter for Wenyan {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let src = std::str::from_utf8(program).map_err(|e| lex::error("utf-8", e.valid_up_to()))?;
        void_stage::nfc::check(src).map_err(|at| lex::error("not-nfc", at))?;
        let body = parse::program(&lex::words(src)?)?;
        let mut m = eval::Machine::new(Meter::new(budget));
        m.run(&body)?;
        Ok(m.meter.finish())
    }
}
