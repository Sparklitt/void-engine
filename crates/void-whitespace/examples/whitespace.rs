//! Runs a program file through `Whitespace` on standard input and prints what it wrote:
//! `cargo run -p void-whitespace --example whitespace -- <program> < <input>`.
#![expect(
    clippy::disallowed_methods,
    reason = "an example is the outside world: it reads the program file the developer names"
)]

use std::io::{Read, Write};

use void_stage::{Budget, Interpreter};
use void_whitespace::Whitespace;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("give a program file")?;
    let program = std::fs::read(path)?;
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let ran = Whitespace
        .run(&program, &input, Budget::default())
        .map_err(|e| format!("{e:?}"))?;
    std::io::stdout().write_all(&ran.output)?;
    Ok(())
}
