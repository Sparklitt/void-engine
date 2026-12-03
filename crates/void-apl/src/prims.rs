//! The primitive functions, monadic and dyadic, on integers and characters. ⎕IO is 1. A result integers cannot
//! hold is refused: a division with a remainder, an overflow, `?` (random, so not reproducible).

use void_stage::RunError;

use crate::array::{self, Array, Scalar};
use crate::fault;

/// The functions that apply item by item and extend a scalar (or one-item array) to the other's shape.
const SCALAR: &str = "+-×÷|⌈⌊*=≠<≤>≥∧∨~";

pub fn monadic(f: char, w: Array) -> Result<Array, RunError> {
    if SCALAR.contains(f) {
        return each1(&w, &|n| scalar1(f, n));
    }
    match f {
        '⍳' => {
            let n = usize::try_from(w.one_num()?).map_err(|_| fault("domain"))?;
            let data = (1..=n)
                .map(|i| Scalar::Num(i64::try_from(i).unwrap_or(i64::MAX)))
                .collect();
            Array::new(vec![n], data)
        }
        '⍴' => Array::vector(w.shape.iter().map(|d| Scalar::Num(count(*d))).collect()),
        ',' => Array::vector(w.data),
        '⌽' => reverse(w),
        '⍉' => transpose(&w),
        '↑' | '⊃' => Ok(match w.first() {
            Scalar::Box(b) => (*b).clone(),
            s => Array::scalar(s),
        }),
        '∊' => Array::vector(enlist(&w)),
        '⍕' => array::format(&w),
        '≢' => Ok(Array::num(count(w.shape.first().copied().unwrap_or(1)))),
        '⊂' => Ok(Array::scalar(w.into_item())),
        '⍋' | '⍒' => grade(&w, f == '⍒'),
        '?' => Err(fault("random")),
        _ => Err(fault("valence")),
    }
}

pub fn dyadic(f: char, a: Array, w: Array) -> Result<Array, RunError> {
    if SCALAR.contains(f) {
        return each2(&a, &w, &|x, y| scalar2(f, x, y));
    }
    match f {
        '⍴' => reshape(&a, w),
        ',' => {
            let mut x = a.data;
            x.extend(w.data);
            Array::vector(x)
        }
        '⌽' => {
            let k = a.one_num()?;
            let mut d = w.data;
            let len = count(d.len());
            if w.shape.len() > 1 {
                return Err(fault("rank"));
            }
            if len > 0 {
                d.rotate_left(usize::try_from(k.rem_euclid(len)).unwrap_or(0));
            }
            Array::new(w.shape, d)
        }
        '↑' | '↓' => take_drop(f == '↑', a.one_num()?, w),
        '⍳' => {
            let hay = a.data;
            let at = |s: &Scalar| count(hay.iter().position(|h| h == s).unwrap_or(hay.len()) + 1);
            Array::new(w.shape, w.data.iter().map(|s| Scalar::Num(at(s))).collect())
        }
        '∊' => {
            let hay = enlist(&w);
            Array::new(
                a.shape.clone(),
                a.data.iter().map(|s| Scalar::Num(i64::from(hay.contains(s)))).collect(),
            )
        }
        '⊤' => encode(&a.nums()?, &w.nums()?),
        '⊥' => decode(&a.nums()?, &w.nums()?),
        '/' => replicate(&a.nums()?, &w),
        '?' => Err(fault("random")),
        _ => Err(fault("valence")),
    }
}

pub fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// Applies `f` to every simple item, through boxes.
pub fn each1(w: &Array, f: &dyn Fn(i64) -> Result<i64, RunError>) -> Result<Array, RunError> {
    let data = w
        .data
        .iter()
        .map(|s| match s {
            Scalar::Num(n) => Ok(Scalar::Num(f(*n)?)),
            Scalar::Char(_) => Err(fault("domain")),
            Scalar::Box(b) => Ok(each1(b, f)?.into_item()),
        })
        .collect::<Result<_, _>>()?;
    Array::new(w.shape.clone(), data)
}

/// Pairs the items of `a` and `w` (one may be a single item, extended), through boxes.
pub fn each2(
    a: &Array,
    w: &Array,
    f: &dyn Fn(&Scalar, &Scalar) -> Result<Scalar, RunError>,
) -> Result<Array, RunError> {
    let shape = match (a.data.len(), w.data.len()) {
        _ if a.shape == w.shape => a.shape.clone(),
        (1, _) => w.shape.clone(),
        (_, 1) => a.shape.clone(),
        _ => return Err(fault("length")),
    };
    let n = a.data.len().max(w.data.len());
    let n = if a.shape == w.shape { a.data.len() } else { n };
    let pick = |x: &Array, i: usize| x.data[if x.data.len() == 1 { 0 } else { i }].clone();
    let data = (0..n)
        .map(|i| match (pick(a, i), pick(w, i)) {
            (Scalar::Box(x), y) => Ok(each2(&x, &Array::scalar(y), f)?.into_item()),
            (x, Scalar::Box(y)) => Ok(each2(&Array::scalar(x), &y, f)?.into_item()),
            (x, y) => f(&x, &y),
        })
        .collect::<Result<_, _>>()?;
    Array::new(shape, data)
}

fn scalar1(f: char, n: i64) -> Result<i64, RunError> {
    let overflow = || fault("overflow");
    Ok(match f {
        '+' | '⌈' | '⌊' => n,
        '-' => n.checked_neg().ok_or_else(overflow)?,
        '×' => n.signum(),
        '|' => n.checked_abs().ok_or_else(overflow)?,
        '÷' if n == 1 || n == -1 => n,
        '÷' => return Err(fault("inexact-division")),
        '~' if n == 0 || n == 1 => 1 - n,
        _ => return Err(fault("domain")),
    })
}

fn scalar2(f: char, x: &Scalar, y: &Scalar) -> Result<Scalar, RunError> {
    if let ('=' | '≠', false) = (f, matches!((x, y), (Scalar::Num(_), Scalar::Num(_)))) {
        return Ok(Scalar::Num(i64::from((x == y) == (f == '='))));
    }
    let (Scalar::Num(a), Scalar::Num(b)) = (x, y) else {
        return Err(fault("domain"));
    };
    let (a, b) = (*a, *b);
    let overflow = || fault("overflow");
    let bool = |v: bool| i64::from(v);
    Ok(Scalar::Num(match f {
        '+' => a.checked_add(b).ok_or_else(overflow)?,
        '-' => a.checked_sub(b).ok_or_else(overflow)?,
        '×' => a.checked_mul(b).ok_or_else(overflow)?,
        '÷' if b == 0 => return Err(fault("division-by-zero")),
        // A fraction needs a float: refused.
        '÷' if a % b != 0 => return Err(fault("inexact-division")),
        '÷' => a.checked_div(b).ok_or_else(overflow)?,
        // APL's residue `a|b` takes the sign of `a`, defined for every sign.
        '|' if a == 0 => b,
        '|' => {
            let r = b.checked_rem(a).ok_or_else(overflow)?;
            if r != 0 && (r < 0) != (a < 0) { r + a } else { r }
        }
        '⌈' => a.max(b),
        '⌊' => a.min(b),
        '*' => {
            let e = u32::try_from(b).map_err(|_| fault("inexact-division"))?;
            a.checked_pow(e).ok_or_else(overflow)?
        }
        '=' => bool(a == b),
        '≠' => bool(a != b),
        '<' => bool(a < b),
        '≤' => bool(a <= b),
        '>' => bool(a > b),
        '≥' => bool(a >= b),
        '∧' | '∨' if !(0..=1).contains(&a) || !(0..=1).contains(&b) => {
            return Err(fault("domain"));
        }
        '∧' => a & b,
        '∨' => a | b,
        _ => return Err(fault("domain")),
    }))
}

fn reshape(a: &Array, w: Array) -> Result<Array, RunError> {
    let shape = a
        .nums()?
        .iter()
        .map(|n| usize::try_from(*n).map_err(|_| fault("domain")))
        .collect::<Result<Vec<_>, _>>()?;
    let n = shape
        .iter()
        .try_fold(1_usize, |acc, d| acc.checked_mul(*d))
        .ok_or(fault("array-size"))?;
    if n > array::MAX_ELEMENTS {
        return Err(fault("array-size"));
    }
    let src = if w.data.is_empty() { vec![w.first()] } else { w.data };
    Array::new(shape, src.iter().cycle().take(n).cloned().collect())
}

fn reverse(w: Array) -> Result<Array, RunError> {
    let cols = w.shape.last().copied().unwrap_or(1).max(1);
    let data = w.data.chunks(cols).flat_map(|row| row.iter().rev().cloned()).collect();
    Array::new(w.shape, data)
}

fn transpose(w: &Array) -> Result<Array, RunError> {
    if w.rank() != 2 {
        return Ok(w.clone());
    }
    let (r, c) = (w.shape[0], w.shape[1]);
    let data = (0..c)
        .flat_map(|j| (0..r).map(move |i| (i, j)))
        .map(|(i, j)| w.data[i * c + j].clone())
        .collect();
    Array::new(vec![c, r], data)
}

fn take_drop(take: bool, k: i64, w: Array) -> Result<Array, RunError> {
    if w.rank() > 1 {
        return Err(fault("rank"));
    }
    let len = w.data.len();
    let n = usize::try_from(k.unsigned_abs()).map_err(|_| fault("array-size"))?;
    let data: Vec<Scalar> = match (take, k >= 0) {
        (true, true) => (0..n)
            .map(|i| w.data.get(i).cloned().unwrap_or_else(|| fill(&w)))
            .collect(),
        (true, false) => (0..n)
            .map(|i| {
                (i + len)
                    .checked_sub(n)
                    .and_then(|j| w.data.get(j))
                    .cloned()
                    .unwrap_or_else(|| fill(&w))
            })
            .collect(),
        (false, true) => w.data.into_iter().skip(n).collect(),
        (false, false) => w.data.into_iter().take(len.saturating_sub(n)).collect(),
    };
    Array::vector(data)
}

/// What `↑` pads with: a blank for characters, zero for numbers.
fn fill(w: &Array) -> Scalar {
    match w.first() {
        Scalar::Char(_) => Scalar::Char(' '),
        _ => Scalar::Num(0),
    }
}

fn enlist(w: &Array) -> Vec<Scalar> {
    w.data
        .iter()
        .flat_map(|s| match s {
            Scalar::Box(b) => enlist(b),
            s => vec![s.clone()],
        })
        .collect()
}

fn grade(w: &Array, down: bool) -> Result<Array, RunError> {
    let nums = w.nums()?;
    let mut idx: Vec<usize> = (0..nums.len()).collect();
    idx.sort_by(|i, j| {
        if down {
            nums[*j].cmp(&nums[*i])
        } else {
            nums[*i].cmp(&nums[*j])
        }
    });
    Array::vector(idx.into_iter().map(|i| Scalar::Num(count(i + 1))).collect())
}

/// `a⊤w`: each number of `w` in the mixed radix `a`, one column per number.
fn encode(radix: &[i64], w: &[i64]) -> Result<Array, RunError> {
    let rows = radix.len();
    let mut data = vec![Scalar::Num(0); rows * w.len()];
    for (j, n) in w.iter().enumerate() {
        let mut n = *n;
        for i in (0..rows).rev() {
            let r = radix[i];
            let d = if r == 0 { n } else { n.rem_euclid(r) };
            data[i * w.len() + j] = Scalar::Num(d);
            n = if r == 0 { 0 } else { (n - d) / r };
        }
    }
    let shape = if w.len() == 1 { vec![rows] } else { vec![rows, w.len()] };
    Array::new(shape, data)
}

fn decode(radix: &[i64], w: &[i64]) -> Result<Array, RunError> {
    let r = |i: usize| if radix.len() == 1 { radix[0] } else { radix[i] };
    if radix.len() != 1 && radix.len() != w.len() {
        return Err(fault("length"));
    }
    let mut n: i64 = 0;
    for (i, d) in w.iter().enumerate() {
        n = n
            .checked_mul(r(i))
            .and_then(|n| n.checked_add(*d))
            .ok_or(fault("overflow"))?;
    }
    Ok(Array::num(n))
}

fn replicate(counts: &[i64], w: &Array) -> Result<Array, RunError> {
    if w.rank() > 1 {
        return Err(fault("rank"));
    }
    if counts.len() != w.data.len() && counts.len() != 1 {
        return Err(fault("length"));
    }
    let mut data = Vec::new();
    for (i, s) in w.data.iter().enumerate() {
        let k = usize::try_from(counts[if counts.len() == 1 { 0 } else { i }]).map_err(|_| fault("domain"))?;
        data.extend(std::iter::repeat_n(s.clone(), k));
        if data.len() > array::MAX_ELEMENTS {
            return Err(fault("array-size"));
        }
    }
    Array::vector(data)
}
