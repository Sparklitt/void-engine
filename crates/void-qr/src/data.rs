//! Codewords to bytes (ISO/IEC 18004 sections 7.4 and 7.6): the blocks de-interleaved and corrected, then the data
//! segments read. Numeric, alphanumeric and byte segments are read; ECI, Kanji, FNC1 and structured append are
//! refused (our seals use none, and each would need tables or context a config does not).

use crate::constants::data::{
    ALPHA, ALPHANUMERIC, BYTE, BYTE_BITS, COUNT_BITS, DECIMAL, DIGIT_BITS, DIGIT_GROUP, MODE_BITS, NUMERIC, PAIR_BITS,
    RANGE_ENDS, SINGLE_BITS, TERMINATOR,
};
use crate::constants::tables::{BLOCKS, ECC_PER_BLOCK};
use crate::grid::{Read, raw_data_modules};
use crate::rs;

/// The corrected data codewords of `read`, then its payload bytes.
pub fn payload(read: Read) -> Result<Vec<u8>, &'static str> {
    let data = correct(read.version, read.level, read.codewords)?;
    segments(&data, read.version)
}

fn correct(version: usize, level: usize, codewords: Vec<u8>) -> Result<Vec<u8>, &'static str> {
    let raw = raw_data_modules(version) / BYTE_BITS;
    if codewords.len() != raw {
        return Err("layout");
    }
    let blocks = usize::from(BLOCKS[level][version - 1]);
    let ecc = usize::from(ECC_PER_BLOCK[level][version - 1]);
    let short = blocks - raw % blocks;
    let short_len = raw / blocks;
    // Short blocks hold one data codeword fewer; the interleaving skips the slot they lack.
    let gap = short_len - ecc;
    let mut split = vec![Vec::with_capacity(short_len + 1); blocks];
    let mut words = codewords.into_iter();
    for i in 0..=short_len {
        for (j, block) in split.iter_mut().enumerate() {
            if i == gap && j < short {
                continue;
            }
            block.push(words.next().ok_or("layout")?);
        }
    }
    let mut data = Vec::with_capacity(raw);
    for mut block in split {
        rs::correct(&mut block, ecc)?;
        data.extend_from_slice(&block[..block.len() - ecc]);
    }
    Ok(data)
}

struct Bits<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Bits<'_> {
    fn left(&self) -> usize {
        self.bytes.len() * BYTE_BITS - self.at
    }

    fn take(&mut self, n: usize) -> Result<u32, &'static str> {
        if n > self.left() {
            return Err("truncated");
        }
        let mut v = 0;
        for _ in 0..n {
            let bit = self.bytes[self.at / BYTE_BITS] >> (BYTE_BITS - 1 - self.at % BYTE_BITS) & 1;
            v = v << 1 | u32::from(bit);
            self.at += 1;
        }
        Ok(v)
    }
}

fn segments(data: &[u8], version: usize) -> Result<Vec<u8>, &'static str> {
    let range = RANGE_ENDS.iter().filter(|end| version > **end).count();
    let mut bits = Bits { bytes: data, at: 0 };
    let mut out = Vec::new();
    while bits.left() >= MODE_BITS {
        let mode = bits.take(MODE_BITS)?;
        let kind = match mode {
            TERMINATOR => break,
            NUMERIC => 0,
            ALPHA => 1,
            BYTE => 2,
            _ => return Err("mode"),
        };
        let count = usize::try_from(bits.take(COUNT_BITS[kind][range])?).map_err(|_| "truncated")?;
        match kind {
            0 => numeric(&mut bits, count, &mut out)?,
            1 => alphanumeric(&mut bits, count, &mut out)?,
            _ => {
                for _ in 0..count {
                    out.push(u8::try_from(bits.take(BYTE_BITS)?).map_err(|_| "truncated")?);
                }
            }
        }
    }
    Ok(out)
}

fn numeric(bits: &mut Bits<'_>, count: usize, out: &mut Vec<u8>) -> Result<(), &'static str> {
    let mut left = count;
    while left > 0 {
        let digits = left.min(DIGIT_GROUP);
        let value = bits.take(DIGIT_BITS[digits])?;
        if value >= DECIMAL.pow(u32::try_from(digits).unwrap_or(0)) {
            return Err("numeric");
        }
        let text = format!("{value:0digits$}");
        out.extend_from_slice(text.as_bytes());
        left -= digits;
    }
    Ok(())
}

fn alphanumeric(bits: &mut Bits<'_>, count: usize, out: &mut Vec<u8>) -> Result<(), &'static str> {
    let size = u32::try_from(ALPHANUMERIC.len()).unwrap_or(0);
    let char_of = |v: u32| {
        ALPHANUMERIC
            .get(usize::try_from(v).unwrap_or(usize::MAX))
            .copied()
            .ok_or("alphanumeric")
    };
    for _ in 0..count / 2 {
        let v = bits.take(PAIR_BITS)?;
        out.push(char_of(v / size)?);
        out.push(char_of(v % size)?);
    }
    if count % 2 == 1 {
        out.push(char_of(bits.take(SINGLE_BITS)?)?);
    }
    Ok(())
}
