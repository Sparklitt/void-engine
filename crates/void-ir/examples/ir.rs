//! Reads a site's IR from a JSON file and lists its routes' pages:
//! `cargo run -p void-ir --example ir -- <site.json>`.
#![expect(
    clippy::disallowed_methods,
    reason = "an example is the outside world: it reads the program file the developer names"
)]

use std::io::Write;

use void_ir::Site;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("give a site's JSON file")?;
    let site: Site = serde_json::from_slice(&std::fs::read(path)?)?;
    let mut out = std::io::stdout();
    for page in site.pages.keys() {
        writeln!(out, "{}", page.as_str())?;
    }
    Ok(())
}
