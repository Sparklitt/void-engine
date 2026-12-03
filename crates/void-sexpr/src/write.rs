//! JSON to S-expressions.

use std::fmt::Write as _;

use serde_json::Value;

use crate::{FALSE, HEX_DIGITS, MAX_DEPTH, NULL, OBJ, TRUE, VEC, needs_hex};

/// Why a JSON value has no S-expression. `depth` is how deep the refused value sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// A number with a fraction or exponent: the IR has none.
    NotInteger {
        /// Arrays and objects around the number.
        depth: usize,
    },
    /// Arrays or objects nested deeper than `SEXPR_DEPTH` (E30).
    TooDeep {
        /// The refused array or object's depth.
        depth: usize,
    },
}

/// Writes `value` in the one spelling of the crate's table.
///
/// # Errors
/// [`WriteError`] when the value holds a fractional number or nests too deep.
pub fn to_sexpr(value: &Value) -> Result<String, WriteError> {
    let mut out = String::new();
    write(value, 0, &mut out)?;
    Ok(out)
}

fn write(value: &Value, depth: usize, out: &mut String) -> Result<(), WriteError> {
    match value {
        Value::Null => out.push_str(NULL),
        Value::Bool(b) => out.push_str(if *b { TRUE } else { FALSE }),
        Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => push_display(out, i),
            (None, Some(u)) => push_display(out, u),
            (None, None) => return Err(WriteError::NotInteger { depth }),
        },
        Value::String(s) => write_string(s, out),
        Value::Array(items) => {
            open(VEC, depth, out)?;
            for item in items {
                out.push(' ');
                write(item, depth + 1, out)?;
            }
            out.push(')');
        }
        Value::Object(map) => {
            open(OBJ, depth, out)?;
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                out.push_str(" (");
                write_string(key, out);
                out.push(' ');
                write(&map[key], depth + 1, out)?;
                out.push(')');
            }
            out.push(')');
        }
    }
    Ok(())
}

fn open(head: &str, depth: usize, out: &mut String) -> Result<(), WriteError> {
    if depth >= MAX_DEPTH {
        return Err(WriteError::TooDeep { depth: depth + 1 });
    }
    out.push('(');
    out.push_str(head);
    Ok(())
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if needs_hex(c) => push_display(out, format_args!("\\x{:0width$x}", u32::from(c), width = HEX_DIGITS)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_display(out: &mut String, value: impl std::fmt::Display) {
    // Writing to a String cannot fail.
    let _ = write!(out, "{value}");
}

impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for WriteError {}
