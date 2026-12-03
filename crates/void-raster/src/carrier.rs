//! Finding the payload box in each container, without decoding a pixel: PNG chunks (PNG specification, section 5),
//! JPEG marker segments (ITU-T T.81 annex B) and ISO base media file format boxes (ISO/IEC 14496-12, AVIF's container).

use crate::constants::carrier::{JPEG_APP11, JPEG_EOI, JPEG_SOI, JPEG_SOS};
use void_stage::RunError;

use crate::{AVIF_UUID, MAGIC, crc32};

/// A box's contents and the byte offset where they start.
pub struct Boxed<'a> {
    pub bytes: &'a [u8],
    pub at: usize,
}

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const PNG_CHUNK: &[u8; 4] = b"voId";
const PNG_END: &[u8; 4] = b"IEND";
const ISO_FTYP: &[u8; 4] = b"ftyp";
const ISO_UUID: &[u8; 4] = b"uuid";
/// Brands that mark an ISOBMFF file as AVIF (an image or an image sequence).
const AVIF_BRANDS: [&[u8; 4]; 2] = [b"avif", b"avis"];

fn fault(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}

/// The one payload box of a PNG, JPEG or AVIF file.
pub fn payload_box(file: &[u8]) -> Result<Boxed<'_>, RunError> {
    let found = if file.starts_with(PNG_SIGNATURE) {
        png(file)?
    } else if file.starts_with(&JPEG_SOI) {
        jpeg(file)?
    } else {
        avif(file)?
    };
    let mut found = found.into_iter();
    let first = found.next().ok_or(fault("no-payload", 0))?;
    if let Some(second) = found.next() {
        return Err(fault("repeated-payload", second.at));
    }
    Ok(first)
}

fn be32(b: &[u8], at: usize) -> Option<usize> {
    let s = b.get(at..at + 4)?;
    usize::try_from(u32::from_be_bytes([s[0], s[1], s[2], s[3]])).ok()
}

fn png(file: &[u8]) -> Result<Vec<Boxed<'_>>, RunError> {
    let mut at = PNG_SIGNATURE.len();
    let mut found = Vec::new();
    loop {
        let len = be32(file, at).ok_or(fault("image", at))?;
        let kind = file.get(at + 4..at + 8).ok_or(fault("image", at))?;
        let data = file.get(at + 8..at + 8 + len).ok_or(fault("image", at))?;
        let sum = be32(file, at + 8 + len).ok_or(fault("image", at))?;
        if usize::try_from(crc32(&file[at + 4..at + 8 + len])).ok() != Some(sum) {
            return Err(fault("image", at));
        }
        if kind == PNG_CHUNK {
            found.push(Boxed {
                bytes: data,
                at: at + 8,
            });
        }
        if kind == PNG_END {
            return Ok(found);
        }
        at += 12 + len;
    }
}

fn jpeg(file: &[u8]) -> Result<Vec<Boxed<'_>>, RunError> {
    let mut at = JPEG_SOI.len();
    let mut found = Vec::new();
    loop {
        let marker = file.get(at..at + 2).ok_or(fault("image", at))?;
        if marker[0] != 0xFF {
            return Err(fault("image", at));
        }
        if matches!(marker[1], JPEG_SOS | JPEG_EOI) {
            return Ok(found);
        }
        let len = file
            .get(at + 2..at + 4)
            .map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])));
        let len = len.filter(|l| *l >= 2).ok_or(fault("image", at))?;
        let data = file.get(at + 4..at + 2 + len).ok_or(fault("image", at))?;
        if marker[1] == JPEG_APP11 && data.starts_with(MAGIC) {
            found.push(Boxed {
                bytes: data,
                at: at + 4,
            });
        }
        at += 2 + len;
    }
}

fn avif(file: &[u8]) -> Result<Vec<Boxed<'_>>, RunError> {
    let mut at = 0;
    let mut found = Vec::new();
    let mut first = true;
    while at < file.len() {
        let size = be32(file, at).ok_or(fault("image", at))?;
        let kind = file.get(at + 4..at + 8).ok_or(fault("image", at))?;
        let (header, size) = match size {
            0 => (8, file.len() - at),
            1 => {
                let large = file.get(at + 8..at + 16).ok_or(fault("image", at))?;
                let large = u64::from_be_bytes(large.try_into().map_err(|_| fault("image", at))?);
                (16, usize::try_from(large).map_err(|_| fault("image", at))?)
            }
            n => (8, n),
        };
        let body = file
            .get(at + header..at + size)
            .filter(|_| size >= header)
            .ok_or(fault("image", at))?;
        if first {
            // The major brand, then the compatible brands after the minor version (ISO/IEC 14496-12, 4.3).
            let (compatible, _) = body.get(8..).unwrap_or_default().as_chunks::<4>();
            let major = body.get(..4).and_then(|b| <&[u8; 4]>::try_from(b).ok());
            let avif = kind == ISO_FTYP && compatible.iter().chain(major).any(|b| AVIF_BRANDS.contains(&b));
            if !avif {
                return Err(fault("image", 0));
            }
            first = false;
        } else if kind == ISO_UUID && body.starts_with(&AVIF_UUID) {
            found.push(Boxed {
                bytes: &body[AVIF_UUID.len()..],
                at: at + header + AVIF_UUID.len(),
            });
        }
        at += size;
    }
    if first {
        return Err(fault("image", 0));
    }
    Ok(found)
}
