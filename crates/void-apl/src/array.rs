//! APL's one data type: a rectangular array of numbers, characters or boxed arrays, and how `⎕←` and `⍕` write it
//! as GNU APL does (a vector on one line, a matrix in right-aligned columns, `¯` for minus).

pub use crate::constants::array::MAX_ELEMENTS;
use std::rc::Rc;

use void_stage::RunError;

use crate::fault;

/// APL's high minus, which writes a negative number.
pub const HIGH_MINUS: char = '¯';
/// What separates the items of a vector, and the columns of a matrix, when an array is written.
const GAP: char = ' ';

/// One item of an array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scalar {
    Num(i64),
    Char(char),
    Box(Rc<Array>),
}

/// An array: its shape (empty for a scalar) and its items in row-major order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Array {
    pub shape: Vec<usize>,
    pub data: Vec<Scalar>,
}

impl Array {
    /// An array of `shape` holding `data`; refused over [`MAX_ELEMENTS`].
    pub fn new(shape: Vec<usize>, data: Vec<Scalar>) -> Result<Self, RunError> {
        if data.len() > MAX_ELEMENTS {
            return Err(fault("array-size"));
        }
        Ok(Self { shape, data })
    }

    pub fn scalar(s: Scalar) -> Self {
        // A boxed simple scalar is that scalar (APL2's enclose of a simple scalar).
        match s {
            Scalar::Box(b) if b.shape.is_empty() && !matches!(b.data[0], Scalar::Box(_)) => Self {
                shape: Vec::new(),
                data: vec![b.data[0].clone()],
            },
            s => Self {
                shape: Vec::new(),
                data: vec![s],
            },
        }
    }

    pub fn num(n: i64) -> Self {
        Self::scalar(Scalar::Num(n))
    }

    pub fn vector(data: Vec<Scalar>) -> Result<Self, RunError> {
        Self::new(vec![data.len()], data)
    }

    pub fn chars(text: &str) -> Self {
        let data: Vec<Scalar> = text.chars().map(Scalar::Char).collect();
        Self {
            shape: vec![data.len()],
            data,
        }
    }

    pub fn rank(&self) -> usize {
        self.shape.len()
    }

    /// The first item, or the array's prototype when it is empty.
    pub fn first(&self) -> Scalar {
        self.data.first().cloned().unwrap_or(Scalar::Num(0))
    }

    /// The array as an item of another: a simple scalar stays itself, anything else is boxed.
    pub fn into_item(self) -> Scalar {
        if self.shape.is_empty() && !matches!(self.data[0], Scalar::Box(_)) {
            self.data[0].clone()
        } else {
            Scalar::Box(Rc::new(self))
        }
    }

    /// The numbers of a simple numeric array.
    pub fn nums(&self) -> Result<Vec<i64>, RunError> {
        self.data
            .iter()
            .map(|s| match s {
                Scalar::Num(n) => Ok(*n),
                _ => Err(fault("domain")),
            })
            .collect()
    }

    /// The one number of a scalar or one-item array.
    pub fn one_num(&self) -> Result<i64, RunError> {
        match self.nums()?.as_slice() {
            [n] => Ok(*n),
            _ => Err(fault("length")),
        }
    }

    pub fn is_simple(&self) -> bool {
        !self.data.iter().any(|s| matches!(s, Scalar::Box(_)))
    }
}

/// A number as APL writes it.
pub fn number(n: i64) -> String {
    if n < 0 {
        format!("{HIGH_MINUS}{}", n.unsigned_abs())
    } else {
        n.to_string()
    }
}

fn item(s: &Scalar) -> Result<String, RunError> {
    match s {
        Scalar::Num(n) => Ok(number(*n)),
        Scalar::Char(c) => Ok(c.to_string()),
        Scalar::Box(_) => Err(fault("display")),
    }
}

/// The lines `⎕←` prints for a simple array of rank 2 or less; a nested array or a higher rank is refused.
pub fn display(a: &Array) -> Result<Vec<String>, RunError> {
    if !a.is_simple() || a.rank() > 2 {
        return Err(fault("display"));
    }
    let chars = a.data.iter().all(|s| matches!(s, Scalar::Char(_))) && !a.data.is_empty();
    let cols = a.shape.last().copied().unwrap_or(1);
    let rows = if a.rank() == 2 { a.shape[0] } else { 1 };
    let cells = a.data.iter().map(item).collect::<Result<Vec<_>, _>>()?;
    if chars {
        return Ok((0..rows).map(|r| cells[r * cols..(r + 1) * cols].concat()).collect());
    }
    let widths: Vec<usize> = (0..cols)
        .map(|c| {
            (0..rows)
                .map(|r| cells[r * cols + c].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |r: usize| {
        let mut out = String::new();
        for (c, w) in widths.iter().enumerate() {
            if c > 0 {
                out.push(GAP);
            }
            let cell = &cells[r * cols + c];
            let pad = if a.rank() == 2 { w - cell.chars().count() } else { 0 };
            out.extend(std::iter::repeat_n(GAP, pad));
            out.push_str(cell);
        }
        out
    };
    Ok((0..rows).map(line).collect())
}

/// `⍕`: a simple array of rank 1 or less as a character vector.
pub fn format(a: &Array) -> Result<Array, RunError> {
    if a.rank() > 1 {
        return Err(fault("rank"));
    }
    let lines = display(a)?;
    Ok(Array::chars(&lines.concat()))
}
