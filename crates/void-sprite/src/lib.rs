//! Pixel art as data: a palette naming one colour per character, and rows of one character per pixel,
//! drawn as an SVG of one path per colour, each horizontal run of a colour one rectangle. Pure: text in, text out.

pub mod constants;
use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::constants::SPRITE_SIDE;
use serde::Deserialize;

/// The character of a pixel left empty; the palette may not name it.
pub const CLEAR: char = '.';

/// A sprite as a site's art file writes it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sprite {
    /// One `#rrggbb` or `#rrggbbaa` colour per one-character key.
    pub palette: BTreeMap<String, String>,
    /// Top to bottom, one character per pixel, every row as wide as the first.
    pub rows: Vec<String>,
}

/// Why a sprite cannot be drawn. Positions and counts only, never the sprite's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpriteError {
    /// No rows, or a first row with no pixels.
    Empty,
    /// Wider or taller than [`crate::constants::SPRITE_SIDE`].
    TooLarge,
    /// A row not as wide as the first.
    Ragged {
        /// The row, from 0.
        row: usize,
    },
    /// A pixel whose character is neither in the palette nor [`CLEAR`].
    Unknown {
        /// The row, from 0.
        row: usize,
        /// The pixel in the row, from 0.
        column: usize,
    },
    /// A palette key that is not one character, or is [`CLEAR`].
    Key {
        /// The entry's index in key order.
        entry: usize,
    },
    /// A palette colour that is not `#rrggbb` or `#rrggbbaa` in lowercase hex.
    Colour {
        /// The entry's index in key order.
        entry: usize,
    },
}

/// Draws `sprite` as a standalone SVG whose user units are its pixels.
///
/// # Errors
/// [`SpriteError`] for an empty, oversized or ragged sprite, an unknown pixel or a bad palette entry.
pub fn svg(sprite: &Sprite) -> Result<String, SpriteError> {
    svg_within(sprite, SPRITE_SIDE)
}

/// Draws `sprite` as [`svg`] does, at most `side` pixels wide and tall: a picture that is no art sprite (a page
/// drawn by the `svg` target) has its own bound.
///
/// # Errors
/// As [`svg`], [`SpriteError::TooLarge`] past `side`.
pub fn svg_within(sprite: &Sprite, side: u64) -> Result<String, SpriteError> {
    let colours = palette(&sprite.palette)?;
    let width = sprite.rows.first().map_or(0, |r| r.chars().count());
    let height = sprite.rows.len();
    if width == 0 {
        return Err(SpriteError::Empty);
    }
    let side = usize::try_from(side).unwrap_or(usize::MAX);
    if width > side || height > side {
        return Err(SpriteError::TooLarge);
    }
    let mut paths: BTreeMap<char, String> = BTreeMap::new();
    for (y, row) in sprite.rows.iter().enumerate() {
        let pixels: Vec<char> = row.chars().collect();
        if pixels.len() != width {
            return Err(SpriteError::Ragged { row: y });
        }
        for (x, run) in runs(&pixels) {
            if pixels[x] == CLEAR {
                continue;
            }
            if !colours.contains_key(&pixels[x]) {
                return Err(SpriteError::Unknown { row: y, column: x });
            }
            let d = paths.entry(pixels[x]).or_default();
            let _ = write!(d, "M{x} {y}h{run}v1h-{run}z");
        }
    }
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" shape-rendering=\"crispEdges\">"
    );
    for (key, d) in &paths {
        let _ = write!(out, "<path fill=\"{}\" d=\"{d}\"/>", colours[key]);
    }
    out.push_str("</svg>\n");
    Ok(out)
}

/// The palette by character, every entry checked.
fn palette(entries: &BTreeMap<String, String>) -> Result<BTreeMap<char, &str>, SpriteError> {
    let mut out = BTreeMap::new();
    for (entry, (key, colour)) in entries.iter().enumerate() {
        let mut chars = key.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return Err(SpriteError::Key { entry });
        };
        if c == CLEAR {
            return Err(SpriteError::Key { entry });
        }
        if !is_colour(colour) {
            return Err(SpriteError::Colour { entry });
        }
        out.insert(c, colour.as_str());
    }
    Ok(out)
}

/// `#` then six or eight lowercase hex digits.
fn is_colour(s: &str) -> bool {
    const RGB: usize = 6;
    const RGBA: usize = 8;
    s.strip_prefix('#').is_some_and(|hex| {
        (hex.len() == RGB || hex.len() == RGBA) && hex.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    })
}

/// Each run of one character in `pixels`: where it starts and how long it is.
fn runs(pixels: &[char]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (x, c) in pixels.iter().enumerate() {
        match out.last_mut() {
            Some((start, len)) if pixels[*start] == *c => *len += 1,
            _ => out.push((x, 1)),
        }
    }
    out
}
