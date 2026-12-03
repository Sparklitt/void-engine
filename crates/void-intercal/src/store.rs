//! Variables: scalars and arrays, each with its stash and IGNORE flag; expressions over them; the I/O of
//! `WRITE IN` and `READ OUT`.

use crate::constants::store::MAX_ELEMENTS;
use std::collections::BTreeMap;

use void_stage::RunError;

use crate::ast::{Expr, Item, Var};
use crate::ops;
use crate::run::fail;

#[derive(Default)]
struct Scalar {
    value: u32,
    ignored: bool,
    stash: Vec<u32>,
}

/// An array's dimensions and elements; an element never assigned since dimensioning is `None` (C-INTERCAL leaves
/// it uninitialised memory, so reading one is refused).
#[derive(Clone, Default)]
struct Shape {
    dims: Vec<usize>,
    data: Vec<Option<u32>>,
}

#[derive(Default)]
struct Array {
    shape: Shape,
    ignored: bool,
    stash: Vec<Shape>,
}

pub(crate) struct Store<'a> {
    scalars: BTreeMap<Var, Scalar>,
    arrays: BTreeMap<Var, Array>,
    input: &'a [u8],
    /// The Turing Text Model's last byte in (`None` after the end of the input) and last value out.
    last_in: Option<u8>,
    last_out: u32,
}

impl<'a> Store<'a> {
    pub(crate) fn new(input: &'a [u8]) -> Self {
        Self {
            scalars: BTreeMap::new(),
            arrays: BTreeMap::new(),
            input,
            last_in: Some(0),
            last_out: 0,
        }
    }

    pub(crate) fn eval(&self, e: &Expr) -> Result<u32, RunError> {
        Ok(match e {
            Expr::Const(c) => *c,
            Expr::Scalar(v) => self.scalars.get(v).map_or(0, |s| s.value),
            Expr::Elem(v, subs) => {
                let i = self.index(*v, subs)?;
                self.arrays[v].shape.data[i].ok_or(fail("unset-element"))?
            }
            Expr::Mingle(a, b) => ops::mingle(self.eval(a)?, self.eval(b)?).ok_or(fail("mingle-overflow"))?,
            Expr::Select(a, b) => ops::select(self.eval(a)?, self.eval(b)?),
            Expr::Unary(op, x) => ops::unary(*op, self.eval(x)?, x.wide()),
        })
    }

    /// The element's position in its array's data (E241 for a wrong rank or an index out of its dimension).
    fn index(&self, array: Var, subs: &[Expr]) -> Result<usize, RunError> {
        let shape = self.arrays.get(&array).map(|a| &a.shape);
        let dims = shape.map_or(&[][..], |s| s.dims.as_slice());
        if dims.len() != subs.len() {
            return Err(fail("subscript"));
        }
        let mut at = 0;
        for (dim, sub) in dims.iter().zip(subs) {
            let v = usize::try_from(self.eval(sub)?).unwrap_or(usize::MAX);
            if v == 0 || v > *dim {
                return Err(fail("subscript"));
            }
            at = at * dim + v - 1;
        }
        Ok(at)
    }

    /// Assigns to a scalar or an element: over 16 bits into a 16-bit one is E275, even when it is ignored.
    pub(crate) fn assign(&mut self, target: &Item, value: u32) -> Result<(), RunError> {
        let (var, at) = match target {
            Item::Scalar(v) => (*v, None),
            Item::Elem(v, subs) => (*v, Some(self.index(*v, subs)?)),
            Item::Const(_) | Item::Array(_) => return Err(fail("unsupported")),
        };
        if !var.kind.wide() && value > crate::constants::ops::MAX_SMALL {
            return Err(fail("overflow"));
        }
        match at {
            None => {
                let s = self.scalars.entry(var).or_default();
                if !s.ignored {
                    s.value = value;
                }
            }
            Some(i) => {
                let a = self.arrays.entry(var).or_default();
                if !a.ignored {
                    a.shape.data[i] = Some(value);
                }
            }
        }
        Ok(())
    }

    /// `,1 <- #2 BY #3`: a new shape, every element unset (E240 for a zero dimension).
    pub(crate) fn dimension(&mut self, array: Var, dims: &[Expr]) -> Result<(), RunError> {
        let mut sizes = Vec::new();
        for d in dims {
            match usize::try_from(self.eval(d)?) {
                Ok(0) => return Err(fail("dimension-zero")),
                Ok(n) => sizes.push(n),
                Err(_) => return Err(fail("array-size")),
            }
        }
        let count = sizes
            .iter()
            .try_fold(1usize, |acc, n| acc.checked_mul(*n))
            .filter(|n| *n <= MAX_ELEMENTS)
            .ok_or(fail("array-size"))?;
        let a = self.arrays.entry(array).or_default();
        if !a.ignored {
            a.shape = Shape {
                dims: sizes,
                data: vec![None; count],
            };
        }
        Ok(())
    }

    pub(crate) fn stash(&mut self, var: Var) {
        if var.kind.is_array() {
            let a = self.arrays.entry(var).or_default();
            a.stash.push(a.shape.clone());
        } else {
            let s = self.scalars.entry(var).or_default();
            s.stash.push(s.value);
        }
    }

    /// Pops a stash (E436 when empty); an ignored variable keeps its value.
    pub(crate) fn retrieve(&mut self, var: Var) -> Result<(), RunError> {
        if var.kind.is_array() {
            let a = self.arrays.entry(var).or_default();
            let shape = a.stash.pop().ok_or(fail("retrieve-unstashed"))?;
            if !a.ignored {
                a.shape = shape;
            }
        } else {
            let s = self.scalars.entry(var).or_default();
            let value = s.stash.pop().ok_or(fail("retrieve-unstashed"))?;
            if !s.ignored {
                s.value = value;
            }
        }
        Ok(())
    }

    pub(crate) fn set_ignored(&mut self, var: Var, ignored: bool) {
        if var.kind.is_array() {
            self.arrays.entry(var).or_default().ignored = ignored;
        } else {
            self.scalars.entry(var).or_default().ignored = ignored;
        }
    }

    /// `WRITE IN`: a number spelled out on one line, or an array's elements in the Turing Text Model.
    pub(crate) fn write_in(&mut self, item: &Item) -> Result<(), RunError> {
        if let Item::Array(var) = item {
            let len = self.vector(*var)?;
            for i in 0..len {
                let c = self.input.split_first().map(|(c, rest)| {
                    self.input = rest;
                    *c
                });
                let value = ops::text_in(self.last_in, c);
                self.last_in = c;
                let a = self.arrays.entry(*var).or_default();
                if !a.ignored {
                    a.shape.data[i] = Some(value);
                }
            }
            return Ok(());
        }
        let end = self
            .input
            .iter()
            .position(|b| *b == b'\n')
            .ok_or(fail("end-of-input"))?;
        let line = &self.input[..end];
        self.input = &self.input[end + 1..];
        let value = ops::spelled(line).map_err(fail)?;
        self.assign(item, value)
    }

    /// `READ OUT`: a number in butchered Roman numerals, or an array's elements as text.
    pub(crate) fn read_out(&mut self, item: &Item) -> Result<Vec<u8>, RunError> {
        let value = match item {
            Item::Const(c) => *c,
            Item::Scalar(v) => self.eval(&Expr::Scalar(*v))?,
            Item::Elem(v, subs) => self.eval(&Expr::Elem(*v, subs.clone()))?,
            Item::Array(var) => {
                self.vector(*var)?;
                let mut out = Vec::new();
                for x in &self.arrays[var].shape.data {
                    let (byte, last) = ops::text_out(self.last_out, x.ok_or(fail("unset-element"))?);
                    self.last_out = last;
                    out.push(byte);
                }
                return Ok(out);
            }
        };
        Ok(ops::roman(value))
    }

    /// The length of a one-dimensional array (E241 for any other rank).
    fn vector(&self, var: Var) -> Result<usize, RunError> {
        match self.arrays.get(&var).map(|a| a.shape.dims.as_slice()) {
            Some(&[len]) => Ok(len),
            _ => Err(fail("subscript")),
        }
    }
}
