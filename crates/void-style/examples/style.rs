//! Writes the stylesheet of two invented themes: `cargo run -p void-style --example style`.

use std::collections::BTreeMap;
use std::io::Write;

use serde_json::json;
use void_ir::Id;
use void_style::{Theme, Themed, stylesheet};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let themes = [
        Theme {
            id: Id::new("night").map_err(|e| format!("{e:?}"))?,
            value: json!({"dark": true, "color-bg": "#07060d", "space-base-px": 16, "space-ratio": "5/4"}),
        },
        Theme {
            id: Id::new("day").map_err(|e| format!("{e:?}"))?,
            value: json!({"dark": false, "color-bg": "#efe2c6"}),
        },
    ];
    let css = stylesheet(
        &themes,
        &BTreeMap::new(),
        &Themed::new(),
        "body{background:var(--color-bg)}\n",
    )
    .map_err(|e| format!("{e:?}"))?;
    write!(std::io::stdout(), "{css}")?;
    Ok(())
}
