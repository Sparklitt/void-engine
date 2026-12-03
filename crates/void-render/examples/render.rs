//! Renders the conformance site's home page to HTML, each message shown as its id:
//! `cargo run -p void-render --example render`.

use std::io::Write;

use void_ir::{Id, MessageRef};
use void_render::{Head, Words, render};

const SITE: &str = include_str!("../tests/conformance/site.sexpr");
const HEAD: &str = include_str!("../tests/conformance/head.sexpr");

/// Words that show each message as its id.
struct Ids;

impl Words for Ids {
    fn lang(&self) -> &'static str {
        "en"
    }
    fn text(&self, message: &MessageRef) -> Option<String> {
        Some(message.id.as_str().to_owned())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let head: Head = serde_json::from_value(void_sexpr::from_sexpr(HEAD).map_err(|e| format!("{e:?}"))?)?;
    let home = Id::new("home").map_err(|e| format!("{e:?}"))?;
    let html = render(SITE, &home, &Ids, &head)?;
    write!(std::io::stdout(), "{html}")?;
    Ok(())
}
