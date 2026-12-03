//! Reed-Solomon decoding over GF(256) as QR Codes use it (ISO/IEC 18004 section 7.5): the field of the polynomial
//! x^8 + x^4 + x^3 + x^2 + 1, a generator with the roots α^0 to α^(n-1). Syndromes, Berlekamp-Massey for the error
//! locator, a Chien search for the positions and Forney's formula for the values; more errors than the code can
//! correct are refused, never guessed.

use crate::constants::rs::{ORDER, PRIMITIVE};

/// Logarithm and exponent tables of the field.
struct Field {
    exp: [u8; 2 * ORDER],
    log: [u8; ORDER + 1],
}

impl Field {
    fn new() -> Self {
        let (mut exp, mut log) = ([0; 2 * ORDER], [0; ORDER + 1]);
        let mut x: u16 = 1;
        for i in 0..ORDER {
            exp[i] = x.to_le_bytes()[0];
            exp[i + ORDER] = exp[i];
            log[usize::from(exp[i])] = u8::try_from(i).unwrap_or(0);
            x <<= 1;
            if x > u16::from(u8::MAX) {
                x ^= PRIMITIVE;
            }
        }
        Self { exp, log }
    }

    fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            return 0;
        }
        self.exp[usize::from(self.log[usize::from(a)]) + usize::from(self.log[usize::from(b)])]
    }

    /// `a / b`; `b` is never 0 where it is called.
    fn div(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            return 0;
        }
        self.exp[usize::from(self.log[usize::from(a)]) + ORDER - usize::from(self.log[usize::from(b)])]
    }

    /// α to the power `n`.
    fn pow(&self, n: usize) -> u8 {
        self.exp[n % ORDER]
    }

    /// `p(x)` for coefficients lowest degree first.
    fn eval_low(&self, p: &[u8], x: u8) -> u8 {
        p.iter().rev().fold(0, |acc, c| self.mul(acc, x) ^ c)
    }
}

/// Corrects `block` (data then error correction codewords, highest degree first) in place; `ecc` codewords protect
/// it. Returns the number of codewords corrected.
///
/// # Errors
/// `"uncorrectable"` when more codewords are wrong than `ecc / 2`.
pub fn correct(block: &mut [u8], ecc: usize) -> Result<usize, &'static str> {
    let f = Field::new();
    let n = block.len();
    let syndromes: Vec<u8> = (0..ecc)
        .map(|j| block.iter().fold(0, |acc, c| f.mul(acc, f.pow(j)) ^ c))
        .collect();
    if syndromes.iter().all(|s| *s == 0) {
        return Ok(0);
    }
    let locator = berlekamp_massey(&f, &syndromes);
    let errors = locator.len() - 1;
    if 2 * errors > ecc {
        return Err("uncorrectable");
    }
    // Ω(x) = S(x) Λ(x) mod x^ecc, lowest degree first.
    let mut omega = vec![0u8; ecc];
    for (i, s) in syndromes.iter().enumerate() {
        for (j, l) in locator.iter().enumerate() {
            if i + j < ecc {
                omega[i + j] ^= f.mul(*s, *l);
            }
        }
    }
    // Λ'(x): in characteristic 2 only the odd terms survive.
    let derivative: Vec<u8> = locator
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, c)| if i % 2 == 1 { *c } else { 0 })
        .collect();
    let mut found = 0;
    for p in 0..n {
        // Position p from the end is the coefficient of x^p; its locator is X = α^p.
        let x_inv = f.pow(ORDER - p % ORDER);
        if f.eval_low(&locator, x_inv) != 0 {
            continue;
        }
        let denominator = f.eval_low(&derivative, x_inv);
        if denominator == 0 {
            return Err("uncorrectable");
        }
        // Forney with the first root α^0: e = X Ω(X^-1) / Λ'(X^-1).
        let magnitude = f.mul(f.pow(p), f.div(f.eval_low(&omega, x_inv), denominator));
        block[n - 1 - p] ^= magnitude;
        found += 1;
    }
    let clean = (0..ecc).all(|j| block.iter().fold(0, |acc, c| f.mul(acc, f.pow(j)) ^ c) == 0);
    if found != errors || !clean {
        return Err("uncorrectable");
    }
    Ok(found)
}

/// The error locator Λ(x), lowest degree first, trimmed to its degree.
#[expect(
    clippy::many_single_char_names,
    reason = "the algorithm's textbook names: C, B, L, m and the syndromes s"
)]
fn berlekamp_massey(f: &Field, s: &[u8]) -> Vec<u8> {
    let (mut c, mut b) = (vec![1u8], vec![1u8]);
    let (mut l, mut m, mut last) = (0usize, 1usize, 1u8);
    for n in 0..s.len() {
        let delta = (1..=l).fold(s[n], |d, i| d ^ f.mul(c.get(i).copied().unwrap_or(0), s[n - i]));
        if delta == 0 {
            m += 1;
            continue;
        }
        let scale = f.div(delta, last);
        let mut next = c.clone();
        if next.len() < b.len() + m {
            next.resize(b.len() + m, 0);
        }
        for (i, bi) in b.iter().enumerate() {
            next[i + m] ^= f.mul(scale, *bi);
        }
        if 2 * l <= n {
            l = n + 1 - l;
            b = c;
            last = delta;
            m = 1;
        } else {
            m += 1;
        }
        c = next;
    }
    c.truncate(l + 1);
    c.resize(l + 1, 0);
    c
}
