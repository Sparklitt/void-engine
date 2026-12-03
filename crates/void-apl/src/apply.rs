//! Applying a function: primitives, dfns, `⎕UCS`, and what the operators derive (reduce and scan along the last
//! axis, each, outer and inner product). Indexing `A[i;j]` with elided axes. Every application is a step (E01).

use void_stage::RunError;

use crate::array::{Array, Scalar};
use crate::eval::{Fun, Item, Machine};
use crate::fault;
use crate::lex::Token;
use crate::prims::{self, count};
use crate::units::units;

impl Machine {
    pub fn apply(&mut self, f: &Fun, a: Option<Array>, w: Array) -> Result<Array, RunError> {
        self.meter.step()?;
        match (f, a) {
            (Fun::Prim(c), None) => prims::monadic(*c, w),
            (Fun::Prim(c), Some(a)) => prims::dyadic(*c, a, w),
            (Fun::Dfn(body), a) => self.dfn(body, a, w),
            (Fun::Ucs, None) => ucs(&w),
            (Fun::Reduce(g), None) => self.along(g, w, false),
            (Fun::Scan(g), None) => self.along(g, w, true),
            (Fun::Each(g), a) => self.each(g, a, w),
            (Fun::Outer(g), Some(a)) => {
                let mut data = Vec::with_capacity(a.data.len() * w.data.len());
                for x in &a.data {
                    for y in &w.data {
                        data.push(
                            self.apply(g, Some(Array::scalar(x.clone())), Array::scalar(y.clone()))?
                                .into_item(),
                        );
                    }
                }
                Array::new([a.shape, w.shape].concat(), data)
            }
            (Fun::Inner(g, h), Some(a)) => self.inner(g, h, &a, &w),
            _ => Err(fault("valence")),
        }
    }

    /// Reduce (or scan) each row along the last axis, right to left as APL does.
    fn along(&mut self, g: &Fun, w: Array, scan: bool) -> Result<Array, RunError> {
        let Some(&n) = w.shape.last() else {
            return Ok(w);
        };
        let mut out = Vec::new();
        for row in w.data.chunks(n.max(1)) {
            if n == 0 {
                break;
            }
            let ends: Vec<usize> = if scan { (1..=n).collect() } else { vec![n] };
            for end in ends {
                let mut acc = Array::scalar(row[end - 1].clone());
                for x in row[..end - 1].iter().rev() {
                    acc = self.apply(g, Some(Array::scalar(x.clone())), acc)?;
                }
                out.push(acc.into_item());
            }
        }
        if n == 0 {
            return identity(g, &w.shape);
        }
        let mut shape = w.shape.clone();
        if !scan {
            shape.pop();
        }
        Array::new(shape, out)
    }

    fn each(&mut self, g: &Fun, a: Option<Array>, w: Array) -> Result<Array, RunError> {
        let unbox = |s: &Scalar| match s {
            Scalar::Box(b) => (**b).clone(),
            s => Array::scalar(s.clone()),
        };
        let Some(a) = a else {
            let data = w
                .data
                .iter()
                .map(|s| Ok(self.apply(g, None, unbox(s))?.into_item()))
                .collect::<Result<_, RunError>>()?;
            return Array::new(w.shape, data);
        };
        let shape = if a.data.len() == 1 {
            w.shape.clone()
        } else {
            a.shape.clone()
        };
        if a.data.len() != 1 && w.data.len() != 1 && a.shape != w.shape {
            return Err(fault("length"));
        }
        let n = a.data.len().max(w.data.len());
        let pick = |x: &Array, i: usize| unbox(&x.data[if x.data.len() == 1 { 0 } else { i }]);
        let data = (0..n)
            .map(|i| Ok(self.apply(g, Some(pick(&a, i)), pick(&w, i))?.into_item()))
            .collect::<Result<_, RunError>>()?;
        Array::new(shape, data)
    }

    /// `a g.h w` for vectors and matrices: each row of `a` with each column of `w`.
    fn inner(&mut self, g: &Fun, h: &Fun, a: &Array, w: &Array) -> Result<Array, RunError> {
        let rows = |x: &Array| if x.rank() == 2 { x.shape[0] } else { 1 };
        let k = a.shape.last().copied().unwrap_or(1);
        let wk = w.shape.first().copied().unwrap_or(1);
        if k != wk || a.rank() > 2 || w.rank() > 2 {
            return Err(fault("length"));
        }
        let (r, c) = (rows(a), if w.rank() == 2 { w.shape[1] } else { 1 });
        let mut data = Vec::new();
        for i in 0..r {
            for j in 0..c {
                let x = Array::vector(a.data[i * k..(i + 1) * k].to_vec())?;
                let y = Array::vector((0..k).map(|m| w.data[m * c + j].clone()).collect())?;
                let paired = self.apply(h, Some(x), y)?;
                data.push(self.along(g, paired, false)?.into_item());
            }
        }
        let mut shape = a.shape[..a.rank().saturating_sub(1)].to_vec();
        shape.extend_from_slice(w.shape.get(1..).unwrap_or(&[]));
        Array::new(shape, data)
    }

    /// `A[i;j;…]`, an elided axis taking all of it; the result's shape joins the indices' shapes.
    pub fn index(&mut self, a: &Array, axes: &[Vec<Token>]) -> Result<Array, RunError> {
        if axes.len() != a.rank().max(1) {
            return Err(fault("rank"));
        }
        let shape = if a.rank() == 0 { vec![1] } else { a.shape.clone() };
        let mut picks = Vec::new();
        let mut out_shape = Vec::new();
        for (axis, toks) in axes.iter().enumerate() {
            let (idx, sh) = if toks.is_empty() {
                ((1..=shape[axis]).map(count).collect(), vec![shape[axis]])
            } else {
                let Item::Array(i) = self.expr(&units(toks)?)? else {
                    return Err(fault("syntax"));
                };
                (i.nums()?, i.shape.clone())
            };
            let idx = idx
                .iter()
                .map(|n| {
                    usize::try_from(*n - 1)
                        .ok()
                        .filter(|n| *n < shape[axis])
                        .ok_or(fault("index"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            picks.push(idx);
            out_shape.extend(sh);
        }
        let mut data = vec![Vec::new()];
        for p in &picks {
            data = data
                .iter()
                .flat_map(|pre| p.iter().map(move |i| [pre.as_slice(), &[*i]].concat()))
                .collect();
        }
        let flat = |pos: &[usize]| pos.iter().zip(&shape).fold(0, |acc, (i, d)| acc * d + i);
        Array::new(out_shape, data.iter().map(|pos| a.data[flat(pos)].clone()).collect())
    }
}

/// `⎕UCS`: characters to code points and back.
fn ucs(w: &Array) -> Result<Array, RunError> {
    let data = w
        .data
        .iter()
        .map(|s| match s {
            Scalar::Char(c) => Ok(Scalar::Num(i64::from(u32::from(*c)))),
            Scalar::Num(n) => u32::try_from(*n)
                .ok()
                .and_then(char::from_u32)
                .map(Scalar::Char)
                .ok_or(fault("domain")),
            Scalar::Box(_) => Err(fault("domain")),
        })
        .collect::<Result<_, _>>()?;
    Array::new(w.shape.clone(), data)
}

/// The reduction of an empty axis: the function's identity, where it has one.
fn identity(g: &Fun, shape: &[usize]) -> Result<Array, RunError> {
    let id = match g {
        Fun::Prim('+' | '-' | '∨' | '≠') => 0,
        Fun::Prim('×' | '÷' | '∧' | '=') => 1,
        _ => return Err(fault("domain")),
    };
    let out = &shape[..shape.len() - 1];
    let n = out.iter().product();
    Array::new(out.to_vec(), vec![Scalar::Num(id); n])
}
