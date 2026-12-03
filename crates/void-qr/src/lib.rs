//! QR Code seals (ISO/IEC 18004, Model 2, versions 1 to 40): a PNG holding one QR Code, read back to the bytes it
//! encodes. The code must stand upright with square modules of a whole number of pixels, as an encoder writes it
//! (qrencode does); a photo, a rotation or a fractional scale is refused (`not-aligned`), never guessed. Damaged
//! modules are corrected as far as the code's error correction allows, then refused (`uncorrectable`, E43).
//!
//! Every module read and every codeword corrected is a step (E01). Pure: the program is the image's bytes.

mod constants;
use crate::constants::{FINDER, LUMA, PER_MILLE, RGB, RGBA, THRESHOLD};

mod data;
mod grid;
mod rs;

use std::io::Cursor;

use png::{ColorType, Decoder, Transformations};
use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// The QR Code reader.
#[derive(Clone, Copy, Debug, Default)]
pub struct Qr;

impl Interpreter for Qr {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let mut meter = Meter::new(budget);
        let (modules, size) = modules(program, &mut meter)?;
        let read = grid::read(&modules, size).map_err(fault)?;
        for _ in 0..read.codewords.len() {
            meter.step()?;
        }
        let bytes = data::payload(read).map_err(fault)?;
        meter.emit(&bytes)?;
        Ok(meter.finish())
    }
}

fn fault(kind: &'static str) -> RunError {
    RunError::Program { kind, at: None }
}

/// The image's pixels, `true` dark, with its width and height.
fn pixels(bytes: &[u8]) -> Result<(Vec<bool>, usize, usize), RunError> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|_| fault("image"))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or_else(|| fault("image"))?];
    let frame = reader.next_frame(&mut buf).map_err(|_| fault("image"))?;
    let (w, h) = (usize::try_from(frame.width), usize::try_from(frame.height));
    let (w, h) = (w.map_err(|_| fault("image"))?, h.map_err(|_| fault("image"))?);
    let channels = match frame.color_type {
        ColorType::Grayscale => 1,
        ColorType::GrayscaleAlpha => 2,
        ColorType::Rgb => RGB,
        ColorType::Rgba => RGBA,
        ColorType::Indexed => return Err(fault("image")),
    };
    let dark = buf[..frame.buffer_size()]
        .chunks_exact(channels)
        .map(|p| {
            let luma = match channels {
                1 | 2 => u32::from(p[0]),
                _ => LUMA.iter().zip(p).map(|(w, c)| w * u32::from(*c)).sum::<u32>() / PER_MILLE,
            };
            let opaque = channels % 2 == 1 || u32::from(p[channels - 1]) >= THRESHOLD;
            opaque && luma < THRESHOLD
        })
        .collect();
    Ok((dark, w, h))
}

/// The code's modules, row by row, and its size in modules.
fn modules(bytes: &[u8], meter: &mut Meter) -> Result<(Vec<bool>, usize), RunError> {
    let (dark, w, h) = pixels(bytes)?;
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for (i, _) in dark.iter().enumerate().filter(|(_, d)| **d) {
        let (x, y) = (i % w, i / w);
        let (x0, y0, x1, y1) = bounds.unwrap_or((x, y, x, y));
        bounds = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
    }
    let (x0, y0, x1, y1) = bounds.ok_or_else(|| fault("no-code"))?;
    let run = dark[y0 * w + x0..y0 * w + w].iter().take_while(|d| **d).count();
    let (span, height) = (x1 - x0 + 1, y1 - y0 + 1);
    let unit = run / FINDER;
    let aligned = unit > 0 && run % FINDER == 0 && span == height && span % unit == 0 && h > 0;
    if !aligned {
        return Err(fault("not-aligned"));
    }
    let size = span / unit;
    let mut out = Vec::with_capacity(size * size);
    for my in 0..size {
        for mx in 0..size {
            meter.step()?;
            out.push(dark[(y0 + my * unit + unit / 2) * w + x0 + mx * unit + unit / 2]);
        }
    }
    Ok((out, size))
}
