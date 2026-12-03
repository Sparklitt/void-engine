//! One memory cell, and how an instruction reads it where chickenpy (Python) and the original (JavaScript) agree.

use crate::constants::value::MAX_SAFE;

/// A memory cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Cell {
    /// Cell 0: the memory itself.
    Memory,
    /// A line of fewer than ten words, as compiled: an opcode (chickenpy's `OPCODE`, an integer that runs as code).
    Op(u8),
    /// A number pushed, computed or read from a line of ten words or more.
    Int(i64),
    /// What `compare` pushes.
    Bool(bool),
    Str(String),
}

/// Why a cell cannot be read the way an instruction needs.
pub(crate) type Refusal = &'static str;

impl Cell {
    /// The cell as a number in arithmetic and comparison: `true` is 1, an opcode its number.
    pub(crate) fn number(&self) -> Result<i64, Refusal> {
        match self {
            Self::Int(n) => Ok(*n),
            Self::Op(n) => Ok(i64::from(*n)),
            Self::Bool(b) => Ok(i64::from(*b)),
            Self::Str(_) | Self::Memory => Err("not-a-number"),
        }
    }

    /// The cell as an index or a character code: JavaScript reads `true` as neither.
    pub(crate) fn index(&self) -> Result<i64, Refusal> {
        match self {
            Self::Bool(_) => Err("bool-index"),
            other => other.number(),
        }
    }

    /// The cell as text, where it is concatenated or printed: Python writes `True` and an opcode's enum name.
    pub(crate) fn text(&self) -> Result<String, Refusal> {
        match self {
            Self::Str(s) => Ok(s.clone()),
            Self::Int(n) => Ok(n.to_string()),
            Self::Bool(_) => Err("bool-text"),
            Self::Op(_) | Self::Memory => Err("opcode-text"),
        }
    }

    /// Whether `fr` jumps on it: zero, `false` and the empty string do not.
    pub(crate) fn truthy(&self) -> bool {
        match self {
            Self::Int(n) => *n != 0,
            Self::Op(n) => *n != 0,
            Self::Bool(b) => *b,
            Self::Str(s) => !s.is_empty(),
            Self::Memory => true,
        }
    }
}

/// `add`: numbers add, and a string with a number or a string concatenates.
pub(crate) fn add(a: &Cell, b: &Cell) -> Result<Cell, Refusal> {
    if matches!(a, Cell::Str(_)) || matches!(b, Cell::Str(_)) {
        return Ok(Cell::Str(a.text()? + &b.text()?));
    }
    safe(a.number()?.checked_add(b.number()?))
}

/// `fox` and `rooster`: both sides must be numbers (Python's `int` and JavaScript's `Number` read strings apart).
pub(crate) fn arithmetic(a: &Cell, b: &Cell, f: fn(i64, i64) -> Option<i64>) -> Result<Cell, Refusal> {
    safe(f(a.number()?, b.number()?))
}

/// `compare`: two numbers or two strings; a string and a number compare equal in JavaScript only.
pub(crate) fn equal(a: &Cell, b: &Cell) -> Result<Cell, Refusal> {
    match (a, b) {
        (Cell::Str(x), Cell::Str(y)) => Ok(Cell::Bool(x == y)),
        (Cell::Str(_), _) | (_, Cell::Str(_)) => Err("mixed-compare"),
        _ => Ok(Cell::Bool(a.number()? == b.number()?)),
    }
}

/// A number both implementations hold exactly.
pub(crate) fn safe(n: Option<i64>) -> Result<Cell, Refusal> {
    match n {
        Some(n) if (-MAX_SAFE..=MAX_SAFE).contains(&n) => Ok(Cell::Int(n)),
        _ => Err("overflow"),
    }
}
