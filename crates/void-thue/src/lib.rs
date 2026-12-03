//! Thue (John Colagioia, 2000) as Chris Pressey's `thue.rb` (Cat's Eye Technologies, public domain) reads and runs
//! it: lines `lhs::=rhs` up to one whose left side is blank, then the initial state, its lines joined. A rule whose
//! right side is `:::` puts the next input line in place of its left side; one that starts with `~` deletes it and
//! prints the rest, or a newline when nothing is left.
//!
//! `thue.rb` applies a rule chosen at random among every match; this interpreter applies, at the leftmost position
//! where a rule matches, the first such rule, so a program whose result does not depend on the order gives the
//! reference's bytes. It refuses what `thue.rb` crashes on or reads as other characters (E81): a byte outside ASCII
//! in the program or the input, and a read past the last input line. Every position looked at is a step (E01); a
//! state or an output past the output budget stops the run (E02). Pure: program and input are bytes.

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// Between a rule's left and right sides.
const ARROW: &[u8] = b"::=";
/// A right side that reads an input line.
const READ: &[u8] = b":::";
/// What starts a right side that prints.
const PRINT: u8 = b'~';

/// The Thue interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Thue;

struct Rule<'a> {
    lhs: &'a [u8],
    rhs: &'a [u8],
}

impl Interpreter for Thue {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let refuse = |kind, at| RunError::Program { kind, at };
        if let Some(at) = program.iter().position(|b| !b.is_ascii()) {
            return Err(refuse("code-point", Some(at)));
        }
        if !input.is_ascii() {
            return Err(refuse("code-point", None));
        }
        let (rules, mut state) = parse(program);
        let mut lines = input.split_inclusive(|&b| b == b'\n').map(chomp);
        let mut meter = Meter::new(budget);
        let too_big = |len: usize| u64::try_from(len).map_or(true, |n| n > budget.output_bytes);
        if too_big(state.len()) {
            return Err(RunError::OutputBudget {
                bytes: budget.output_bytes,
            });
        }
        loop {
            let Some((pos, rule)) = leftmost(&rules, &state, &mut meter)? else {
                return Ok(meter.finish());
            };
            let read;
            let replacement = if rule.rhs == READ {
                read = lines.next().ok_or(refuse("input-end", None))?;
                read
            } else if let Some((&PRINT, text)) = rule.rhs.split_first() {
                meter.emit(if text.is_empty() { b"\n" } else { text })?;
                &[][..]
            } else {
                rule.rhs
            };
            state.splice(pos..pos + rule.lhs.len(), replacement.iter().copied());
            if too_big(state.len()) {
                return Err(RunError::OutputBudget {
                    bytes: budget.output_bytes,
                });
            }
        }
    }
}

/// The leftmost position where a rule matches and the first rule matching there; a step per position looked at.
fn leftmost<'r, 'a>(
    rules: &'r [Rule<'a>],
    state: &[u8],
    meter: &mut Meter,
) -> Result<Option<(usize, &'r Rule<'a>)>, RunError> {
    for pos in 0..state.len() {
        meter.step()?;
        let rest = &state[pos..];
        if let Some(rule) = rules.iter().find(|r| rest.starts_with(r.lhs)) {
            return Ok(Some((pos, rule)));
        }
    }
    meter.step()?;
    Ok(None)
}

/// The rules and the initial state, as `thue.rb` reads them line by line.
fn parse(program: &[u8]) -> (Vec<Rule<'_>>, Vec<u8>) {
    let mut rules = Vec::new();
    let mut state = Vec::new();
    let mut body = false;
    for line in program.split_inclusive(|&b| b == b'\n').map(chomp) {
        if body {
            state.extend_from_slice(line);
            continue;
        }
        let Some(at) = line.windows(ARROW.len()).position(|w| w == ARROW) else {
            continue;
        };
        let lhs = &line[..at];
        // Ruby's `\s`: space, tab, line feed, vertical tab, form feed, carriage return.
        if lhs.iter().all(|b| matches!(b, b' ' | b'\t'..=b'\r')) {
            body = true;
        } else {
            rules.push(Rule {
                lhs,
                rhs: &line[at + ARROW.len()..],
            });
        }
    }
    (rules, state)
}

/// A line without its end, as Ruby's `chomp` leaves it: a line feed, then one carriage return.
fn chomp(line: &[u8]) -> &[u8] {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line)
}
