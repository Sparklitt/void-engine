//! Checks the paths a target would write: one safe, one leaving its folder.
//! `cargo run -p void-target --example target`.

use std::io::Write;

use void_target::{File, check_files};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = |path: &str| File {
        path: path.to_owned(),
        bytes: Vec::new(),
    };
    let mut out = std::io::stdout();
    writeln!(out, "{:?}", check_files(&[file("en/index.html")]))?;
    writeln!(out, "{:?}", check_files(&[file("../escape.html")]))?;
    Ok(())
}
