//! Fossils: AVIF, JPEG and PNG images carrying a fragment in a lossless box beside their pixels, so
//! re-encoding the picture cannot damage it (E03). The box is a PNG ancillary chunk `voId`, a JPEG APP11 segment or an
//! AVIF top-level `uuid` box, and holds [`MAGIC`], a format version, the payload's length and its CRC-32, then the
//! payload. A box stripped by an optimizer (E04), a checksum that does not match, two boxes, or a container that is no
//! image is a typed error; the build names the file. Every byte checked is a step (E01). Pure.

mod constants;
use crate::constants::{CRC_POLY, HEADER};

mod carrier;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// What opens every payload box: the project and what the box is.
pub const MAGIC: &[u8] = b"VOID.brr/fossil";
/// The payload format this reader knows.
pub const VERSION: u8 = 1;
/// The UUID of the AVIF box (random, fixed for ever: a stored name).
pub const AVIF_UUID: [u8; 16] = *b"\x5e\x0a\x1d\xb7\x3c\x41\x4f\x9e\x8a\x07\x62\xd4\x19\xc3\xf0\x2b";

/// The fossil reader.
#[derive(Clone, Copy, Debug, Default)]
pub struct Raster;

impl Interpreter for Raster {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let mut meter = Meter::new(budget);
        // Every byte is a step before any is read, so a file over the budget costs nothing to refuse.
        for _ in 0..program.len() {
            meter.step()?;
        }
        let boxed = carrier::payload_box(program)?;
        let payload = unwrap(boxed.bytes).map_err(|kind| RunError::Program {
            kind,
            at: Some(boxed.at),
        })?;
        meter.emit(payload)?;
        Ok(meter.finish())
    }
}

/// The payload of a box, checked.
fn unwrap(b: &[u8]) -> Result<&[u8], &'static str> {
    let rest = b.strip_prefix(MAGIC).ok_or("payload")?;
    if rest.len() < HEADER {
        return Err("payload");
    }
    if rest[0] != VERSION {
        return Err("payload-version");
    }
    let len = usize::try_from(u32::from_be_bytes([rest[1], rest[2], rest[3], rest[4]])).map_err(|_| "payload")?;
    let sum = u32::from_be_bytes([rest[5], rest[6], rest[7], rest[8]]);
    let payload = &rest[HEADER..];
    if payload.len() != len {
        return Err("payload-length");
    }
    if crc32(payload) != sum {
        return Err("checksum");
    }
    Ok(payload)
}

/// CRC-32 (IEEE), bit by bit: a fossil is small, and a table would be a second spelling of the polynomial.
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for b in bytes {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ CRC_POLY } else { crc >> 1 };
        }
    }
    !crc
}
