//! Draws a sprite read from a JSON file as SVG:
//! `cargo run -p void-sprite --example sprite -- <sprite.json>`.
#![expect(
    clippy::disallowed_methods,
    reason = "an example is the outside world: it reads the program file the developer names"
)]

use std::io::Write;

use void_sprite::{Sprite, svg};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("give a sprite's JSON file")?;
    let sprite: Sprite = serde_json::from_slice(&std::fs::read(path)?)?;
    let drawn = svg(&sprite).map_err(|e| format!("{e:?}"))?;
    writeln!(std::io::stdout(), "{drawn}")?;
    Ok(())
}
