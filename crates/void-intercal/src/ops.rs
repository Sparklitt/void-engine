//! The operators and the I/O formats, as C-INTERCAL's runtime (`cesspool.c`) computes them.

use crate::ast::Logic;
use crate::constants::ops::{DECIMAL, DIGITS, EQUIV, LARGE_BITS, MAX_SMALL, OVERBAR, SMALL_BITS, TRANS};

/// Mingle (`$`): the bits of `a` and `b` interleaved, `b`'s lowest lowest. Operands over 16 bits are E533.
pub(crate) fn mingle(a: u32, b: u32) -> Option<u32> {
    if a > MAX_SMALL || b > MAX_SMALL {
        return None;
    }
    Some((0..SMALL_BITS).fold(0, |acc, i| {
        acc | ((a >> i) & 1) << (2 * i + 1) | ((b >> i) & 1) << (2 * i)
    }))
}

/// Select (`~`): the bits of `a` where `b` has ones, packed towards the lowest bit.
pub(crate) fn select(a: u32, b: u32) -> u32 {
    let mut out = 0;
    let mut k = 0;
    for i in 0..LARGE_BITS {
        if (b >> i) & 1 == 1 {
            out |= ((a >> i) & 1) << k;
            k += 1;
        }
    }
    out
}

/// A unary operator on a `wide` (32-bit) or 16-bit value: each bit with the next higher, the top with the lowest.
pub(crate) fn unary(op: Logic, x: u32, wide: bool) -> u32 {
    let bits = if wide { LARGE_BITS } else { SMALL_BITS };
    let rotated = (x >> 1) | ((x & 1) << (bits - 1));
    match op {
        Logic::And => x & rotated,
        Logic::Or => x | rotated,
        Logic::Xor => x ^ rotated,
    }
}

/// `READ OUT` of a number: C-INTERCAL's butchered Roman numerals, the overbars on a line above, then a newline.
pub(crate) fn roman(mut value: u32) -> Vec<u8> {
    if value == 0 {
        return b"_\n\n".to_vec();
    }
    let (mut numerals, mut bars) = (Vec::new(), Vec::new());
    let mut place = 0;
    while value > 0 {
        let digit = (value % DECIMAL) as usize;
        for &col in TRANS[digit].iter().rev() {
            numerals.push(EQUIV[place][col]);
            bars.push(OVERBAR[place][col]);
        }
        value /= DECIMAL;
        place += 1;
    }
    numerals.reverse();
    bars.reverse();
    let mut out = bars;
    out.push(b'\n');
    out.extend(numerals);
    out.push(b'\n');
    out
}

/// One `WRITE IN` number from a line (without its newline): digits spelled out, separated by spaces.
pub(crate) fn spelled(line: &[u8]) -> Result<u32, &'static str> {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let mut value: Option<u32> = None;
    for word in line.split(|b| *b == b' ').filter(|w| !w.is_empty()) {
        let digit = DIGITS
            .iter()
            .find(|(name, _)| name.as_bytes() == word)
            .map(|d| d.1)
            .ok_or("not-a-number")?;
        let acc = value.unwrap_or(0);
        value = Some(
            acc.checked_mul(DECIMAL)
                .and_then(|v| v.checked_add(digit))
                .ok_or("overflow")?,
        );
    }
    value.ok_or("end-of-input")
}

/// The Turing Text Model's output: the byte for `x` after the previous output `last`; returns it and the new `last`.
pub(crate) fn text_out(last: u32, x: u32) -> (u8, u32) {
    let c = last.wrapping_sub(x);
    (c.to_le_bytes()[0].reverse_bits(), c)
}

/// Its input: the value stored for byte `c` (`None` at the end of the input, which stores 256) after `last`.
pub(crate) fn text_in(last: Option<u8>, c: Option<u8>) -> u32 {
    /// What the end of the input reads as, and what C's `EOF` subtracts as.
    const END: u32 = 256;
    let last = last.map_or(u32::MAX, u32::from);
    match c {
        None => END,
        Some(c) => u32::from(c).wrapping_sub(last) % END,
    }
}
