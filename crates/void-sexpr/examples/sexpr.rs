//! Prints a JSON file as its one S-expression spelling, then reads it back:
//! `cargo run -p void-sexpr --example sexpr -- <file.json>`.
#![expect(
    clippy::disallowed_methods,
    reason = "an example is the outside world: it reads the program file the developer names"
)]

use std::io::Write;

use void_sexpr::{from_sexpr, to_sexpr};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("give a JSON file")?;
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let sexpr = to_sexpr(&json).map_err(|e| format!("{e:?}"))?;
    let back = from_sexpr(&sexpr).map_err(|e| format!("{e:?}"))?;
    assert_eq!(back, json, "one value, one spelling");
    writeln!(std::io::stdout(), "{sexpr}")?;
    Ok(())
}
