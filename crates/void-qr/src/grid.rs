//! A QR Code's modules read back into codewords (ISO/IEC 18004 sections 7.7 to 7.9): the format and version
//! information by nearest valid codeword, the function patterns skipped, the mask undone, the zigzag walked.

pub use crate::constants::grid::MAX_VERSION;
use crate::constants::grid::{
    ALIGNMENT_GROUP, ALIGNMENT_ODD_STEP, ALIGNMENT_ODD_VERSION, BASE_SIZE, CODEWORD_BITS, FINDER_AREA, FORMAT_BITS,
    FORMAT_CHECK_BITS, FORMAT_DATA_BITS, FORMAT_FIRST_COPY, FORMAT_GENERATOR, FORMAT_LINE, FORMAT_MASK, FORMAT_SPLIT,
    GROWTH, LEVEL_BITS, MASK_BITS, MASKS, MAX_DISTANCE, TIMING, VERSION_BITS, VERSION_BLOCK_LONG, VERSION_BLOCK_OFFSET,
    VERSION_BLOCK_WIDTH, VERSION_CHECK_BITS, VERSION_GENERATOR, VERSIONED,
};
use crate::constants::tables::RAW_DATA_MODULES;

/// What the modules say about the code: its version, error correction level (table index) and codewords.
pub struct Read {
    pub version: usize,
    pub level: usize,
    pub codewords: Vec<u8>,
}

/// Reads a square of modules (`true` dark), row by row.
pub fn read(modules: &[bool], size: usize) -> Result<Read, &'static str> {
    let version = size
        .checked_sub(BASE_SIZE)
        .filter(|n| n % GROWTH == 0)
        .map(|n| n / GROWTH)
        .filter(|v| (1..=MAX_VERSION).contains(v))
        .ok_or("size")?;
    let at = |x: usize, y: usize| modules[y * size + x];
    let (level, mask) = format(&at, size)?;
    if version >= VERSIONED && version_info(&at, size)? != version {
        return Err("version-mismatch");
    }
    let function = function_modules(version, size);
    let mut bits = Vec::new();
    let mut right = size - 1;
    loop {
        if right == TIMING {
            right -= 1;
        }
        let upward = (right + 1) & 2 == 0;
        for vert in 0..size {
            let y = if upward { size - 1 - vert } else { vert };
            for x in [right, right - 1] {
                if !function[y * size + x] {
                    bits.push(at(x, y) ^ masked(mask, x, y));
                }
            }
        }
        if right < 2 {
            break;
        }
        right -= 2;
    }
    let codewords = bits
        .as_chunks::<CODEWORD_BITS>()
        .0
        .iter()
        .map(|b| b.iter().fold(0u8, |acc, bit| acc << 1 | u8::from(*bit)))
        .collect();
    Ok(Read {
        version,
        level,
        codewords,
    })
}

/// Whether mask pattern `mask` inverts the module at (`x`, `y`) (table 10).
fn masked(mask: u32, x: usize, y: usize) -> bool {
    usize::try_from(mask)
        .ok()
        .and_then(|m| MASKS.get(m))
        .is_some_and(|f| f(x, y))
}

/// The remainder of `data` shifted by `degree` bits, divided by `generator`: a BCH code's check bits.
fn bch(data: u32, generator: u32, degree: u32) -> u32 {
    let mut rem = data;
    for _ in 0..degree {
        rem = (rem << 1) ^ ((rem >> (degree - 1)) * generator);
    }
    data << degree | rem
}

/// The valid codeword nearest to `found` among `candidates` (value, codeword), within [`MAX_DISTANCE`].
fn nearest(found: &[u32], candidates: impl Iterator<Item = (u32, u32)>) -> Option<u32> {
    candidates
        .flat_map(|(value, word)| found.iter().map(move |f| ((f ^ word).count_ones(), value)))
        .filter(|(d, _)| *d <= MAX_DISTANCE)
        .min()
        .map(|(_, value)| value)
}

/// The error correction level (table index) and mask, from either copy of the format information.
fn format(at: &impl Fn(usize, usize) -> bool, size: usize) -> Result<(usize, u32), &'static str> {
    let (mut first, mut second) = (0u32, 0u32);
    for (i, (x1, y1)) in FORMAT_FIRST_COPY.into_iter().enumerate() {
        let (x2, y2) = if i < FORMAT_SPLIT {
            (size - 1 - i, FORMAT_LINE)
        } else {
            (FORMAT_LINE, size - FORMAT_BITS + i)
        };
        first |= u32::from(at(x1, y1)) << i;
        second |= u32::from(at(x2, y2)) << i;
    }
    let words =
        (0..1u32 << FORMAT_DATA_BITS).map(|data| (data, bch(data, FORMAT_GENERATOR, FORMAT_CHECK_BITS) ^ FORMAT_MASK));
    let data = nearest(&[first, second], words).ok_or("format")?;
    let level = LEVEL_BITS
        .iter()
        .position(|b| *b == data >> MASK_BITS)
        .ok_or("format")?;
    Ok((level, data & ((1 << MASK_BITS) - 1)))
}

/// The version, from either copy of the version information.
fn version_info(at: &impl Fn(usize, usize) -> bool, size: usize) -> Result<usize, &'static str> {
    let (mut first, mut second) = (0u32, 0u32);
    for i in 0..VERSION_BITS {
        let (a, b) = (
            size - VERSION_BLOCK_OFFSET + i % VERSION_BLOCK_WIDTH,
            i / VERSION_BLOCK_WIDTH,
        );
        first |= u32::from(at(a, b)) << i;
        second |= u32::from(at(b, a)) << i;
    }
    let (min, max) = (
        u32::try_from(VERSIONED).unwrap_or(0),
        u32::try_from(MAX_VERSION).unwrap_or(0),
    );
    let words = (min..=max).map(|v| (v, bch(v, VERSION_GENERATOR, VERSION_CHECK_BITS)));
    let v = nearest(&[first, second], words).ok_or("version")?;
    usize::try_from(v).map_err(|_| "version")
}

/// The centres of the alignment patterns along each axis (Annex E), as Nayuki's generator computes them.
fn alignment_positions(version: usize, size: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / ALIGNMENT_GROUP + 2;
    let step = if version == ALIGNMENT_ODD_VERSION {
        ALIGNMENT_ODD_STEP
    } else {
        (version * GROWTH + count * 2 + 1) / (count * 2 - 2) * 2
    };
    let mut out: Vec<usize> = (0..count - 1).map(|i| size - 1 - TIMING - i * step).collect();
    out.push(TIMING);
    out.reverse();
    out
}

/// Which modules are function patterns, format or version information: they hold no data.
fn function_modules(version: usize, size: usize) -> Vec<bool> {
    let mut f = vec![false; size * size];
    let far = size - (FINDER_AREA - 1);
    let block = size - VERSION_BLOCK_OFFSET..size - VERSION_BLOCK_OFFSET + VERSION_BLOCK_WIDTH;
    for y in 0..size {
        for x in 0..size {
            let finder = (x < FINDER_AREA && (y < FINDER_AREA || y >= far)) || (x >= far && y < FINDER_AREA);
            let versioned = version >= VERSIONED
                && (block.contains(&x) && y < VERSION_BLOCK_LONG || block.contains(&y) && x < VERSION_BLOCK_LONG);
            f[y * size + x] = finder || x == TIMING || y == TIMING || versioned;
        }
    }
    let centres = alignment_positions(version, size);
    let last = centres.len().saturating_sub(1);
    for (i, cy) in centres.iter().enumerate() {
        for (j, cx) in centres.iter().enumerate() {
            // The three corners hold finder patterns instead.
            if (i == 0 && (j == 0 || j == last)) || (i == last && j == 0) {
                continue;
            }
            for y in cy - 2..=cy + 2 {
                for x in cx - 2..=cx + 2 {
                    f[y * size + x] = true;
                }
            }
        }
    }
    f
}

/// Data modules of `version`: all but the function patterns (table 1).
pub fn raw_data_modules(version: usize) -> usize {
    version
        .checked_sub(1)
        .and_then(|i| RAW_DATA_MODULES.get(i))
        .map_or(0, |n| usize::from(*n))
}
