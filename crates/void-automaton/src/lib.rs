//! Elementary cellular automata (Wolfram, 1983), Rule 110 by default of our programs: a row of cells, each next
//! generation reading every cell with its two neighbours as a three-bit number and taking that bit of the rule.
//! Cells beyond the row are off. A program (a `.rule` file) is lines of `key value`, `;` starting a comment:
//!
//! - `rule` 0 to 255; `width` 1 to [`MAX_WIDTH`]; `generations`, how many rows after the seed;
//! - `seed`, the first row as `.` (off) and `#` (on), exactly `width` cells; absent, one cell on at the right end;
//! - `prefix`, an id: the machine prints `{"site":{"tokens":{...}}}` with `<prefix>-<k>-px` = the cells on in row k,
//!   for every row from the seed (k = 0) on, the token sequence the mosaic grows.
//!
//! Every cell computed is a step (E01). A key missing, repeated or unknown, or a value out of range, is a typed
//! error at its line. Pure.

mod constants;
pub use crate::constants::MAX_WIDTH;
use crate::constants::{KEYS, RULES};
use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// What starts a comment.
const COMMENT: char = ';';
const ON: u8 = b'#';
const OFF: u8 = b'.';

/// The automaton machine.
#[derive(Clone, Copy, Debug, Default)]
pub struct Automaton;

impl Interpreter for Automaton {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let p = Program::read(program)?;
        let mut meter = Meter::new(budget);
        // Each row is printed once the next one is computed, so a row too wide for the budget prints nothing.
        let mut row = p.seed.clone();
        let head = format!("{{\"site\":{{\"tokens\":{{{}", token(&p.prefix, 0, &row));
        for k in 1..=p.generations {
            row = next(&row, p.rule, &mut meter)?;
            if k == 1 {
                meter.emit(head.as_bytes())?;
            }
            meter.emit(format!(",{}", token(&p.prefix, k, &row)).as_bytes())?;
        }
        if p.generations == 0 {
            meter.emit(head.as_bytes())?;
        }
        meter.emit(b"}}}")?;
        Ok(meter.finish())
    }
}

/// The row after `row` under `rule`.
fn next(row: &[bool], rule: u8, meter: &mut Meter) -> Result<Vec<bool>, RunError> {
    let mut out = Vec::with_capacity(row.len());
    for i in 0..row.len() {
        meter.step()?;
        let left = i.checked_sub(1).is_some_and(|l| row[l]);
        let right = row.get(i + 1).copied().unwrap_or(false);
        let n = u8::from(left) << 2 | u8::from(row[i]) << 1 | u8::from(right);
        out.push(rule >> n & 1 == 1);
    }
    Ok(out)
}

fn token(prefix: &str, k: u64, row: &[bool]) -> String {
    let on = row.iter().filter(|c| **c).count();
    format!("\"{prefix}-{k}-px\":{{\"px\":{on}}}")
}

struct Program {
    rule: u8,
    generations: u64,
    seed: Vec<bool>,
    prefix: String,
}

impl Program {
    fn read(program: &[u8]) -> Result<Self, RunError> {
        let text = std::str::from_utf8(program).map_err(|e| error("not-utf8", e.valid_up_to()))?;
        let mut fields: [Option<(&str, usize)>; KEYS.len()] = [None; KEYS.len()];
        let mut at = 0;
        for line in text.split('\n') {
            let start = at;
            at += line.len() + 1;
            let line = line.split(COMMENT).next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (key, value) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let slot = KEYS.iter().position(|k| *k == key).ok_or(error("unknown-key", start))?;
            if fields[slot].replace((value.trim(), start)).is_some() {
                return Err(error("repeated-key", start));
            }
        }
        let [rule, width, generations, seed, prefix] = fields;
        let missing = error("missing-key", text.len());
        let (rule, width, generations, prefix) = (
            rule.ok_or(missing.clone())?,
            width.ok_or(missing.clone())?,
            generations.ok_or(missing.clone())?,
            prefix.ok_or(missing)?,
        );
        let r: u32 = number(rule)?;
        let rule_byte = u8::try_from(r)
            .ok()
            .filter(|_| r < RULES)
            .ok_or(error("rule-range", rule.1))?;
        let w: usize = number(width)?;
        if w == 0 || w > MAX_WIDTH {
            return Err(error("width-range", width.1));
        }
        let seed = match seed {
            Some((cells, at)) => read_seed(cells, w).ok_or(error("seed", at))?,
            None => (0..w).map(|i| i + 1 == w).collect(),
        };
        let id = prefix
            .0
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if prefix.0.is_empty() || !id || !prefix.0.starts_with(|c: char| c.is_ascii_lowercase()) {
            return Err(error("prefix", prefix.1));
        }
        Ok(Self {
            rule: rule_byte,
            generations: number(generations)?,
            seed,
            prefix: prefix.0.to_owned(),
        })
    }
}

fn read_seed(cells: &str, width: usize) -> Option<Vec<bool>> {
    let row: Option<Vec<bool>> = cells
        .bytes()
        .map(|b| (b == ON || b == OFF).then_some(b == ON))
        .collect();
    row.filter(|r| r.len() == width)
}

fn number<T: std::str::FromStr>((value, at): (&str, usize)) -> Result<T, RunError> {
    let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
    digits.then(|| value.parse().ok()).flatten().ok_or(error("number", at))
}

fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}
