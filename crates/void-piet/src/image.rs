//! A PNG program as a grid of Piet colours, one pixel per codel.

use crate::constants::image::{COLOURS, RGB, RGBA, WHITE};
pub use crate::constants::image::{HUES, LIGHTS};
use std::io::Cursor;

use png::{ColorType, Decoder, Transformations};
use void_stage::RunError;

use crate::fault;

/// What a codel is: one of the eighteen colours (hue 0..6 from red, lightness 0..3 from light), white or black.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codel {
    Colour { hue: u8, light: u8 },
    White,
    Black,
}

/// Samples per pixel of each PNG colour type, after expansion to 8 bits.
const GRAY: usize = 1;
const GRAY_ALPHA: usize = 2;

const BLACK: [u8; RGB] = [0x00, 0x00, 0x00];

/// The program's codels, row by row.
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub codels: Vec<Codel>,
}

impl Grid {
    pub fn at(&self, x: usize, y: usize) -> Codel {
        self.codels[y * self.width + x]
    }
}

/// Decodes `bytes` as a PNG; a pixel of another colour than the twenty is refused with its index (E38).
pub fn decode(bytes: &[u8]) -> Result<Grid, RunError> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|_| fault("image"))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or_else(|| fault("image"))?];
    let frame = reader.next_frame(&mut buf).map_err(|_| fault("image"))?;
    let channels = match frame.color_type {
        ColorType::Grayscale => GRAY,
        ColorType::GrayscaleAlpha => GRAY_ALPHA,
        ColorType::Rgb => RGB,
        ColorType::Rgba => RGBA,
        ColorType::Indexed => return Err(fault("image")),
    };
    let width = usize::try_from(frame.width).map_err(|_| fault("image"))?;
    let height = usize::try_from(frame.height).map_err(|_| fault("image"))?;
    let mut codels = Vec::with_capacity(width * height);
    for (i, px) in buf[..frame.buffer_size()].chunks_exact(channels).enumerate() {
        let rgb = if channels < RGB {
            [px[0]; RGB]
        } else {
            [px[0], px[1], px[2]]
        };
        codels.push(codel(rgb).ok_or(RunError::Program {
            kind: "unknown-colour",
            at: Some(i),
        })?);
    }
    Ok(Grid { width, height, codels })
}

fn codel(rgb: [u8; RGB]) -> Option<Codel> {
    match rgb {
        WHITE => return Some(Codel::White),
        BLACK => return Some(Codel::Black),
        _ => {}
    }
    COLOURS.iter().zip(0..).find_map(|(row, light)| {
        row.iter()
            .zip(0..)
            .find(|(c, _)| **c == rgb)
            .map(|(_, hue)| Codel::Colour { hue, light })
    })
}
