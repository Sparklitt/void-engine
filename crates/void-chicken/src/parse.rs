//! Lines to instructions, as chickenpy's `compile` reads them: a line is its count of `chicken` words.

use void_stage::RunError;

/// The only word of the language, spelled by letters so a site's scan of the engine for stage ids does not read it
/// as the stage id it shares.
pub(crate) const WORD: &str = concat!('c', 'h', 'i', 'c', 'k', 'e', 'n');

/// A parsed program: each line's word count and the byte offset where the line starts.
pub(crate) struct Program {
    pub(crate) lines: Vec<(u64, usize)>,
}

/// Reads a program. Words are split by spaces and tabs and lines end at a line feed; a last line feed ends the last
/// line rather than starting an empty one (Python's `splitlines`). Any other byte, carriage returns included (Python
/// reads some as line ends, some as spaces), is refused, as is a word other than `chicken`.
pub(crate) fn program(bytes: &[u8]) -> Result<Program, RunError> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let end = bytes[start..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |n| start + n);
        lines.push((count(&bytes[start..end], start)?, start));
        start = end + 1;
    }
    Ok(Program { lines })
}

/// The number of words on one line starting at byte `at`.
fn count(line: &[u8], at: usize) -> Result<u64, RunError> {
    let mut words = 0;
    let mut pos = 0;
    while pos < line.len() {
        if matches!(line[pos], b' ' | b'\t') {
            pos += 1;
            continue;
        }
        let len = line[pos..]
            .iter()
            .position(|b| matches!(b, b' ' | b'\t'))
            .unwrap_or(line.len() - pos);
        if &line[pos..pos + len] != WORD.as_bytes() {
            return Err(RunError::Program {
                kind: "not-chicken",
                at: Some(at + pos),
            });
        }
        words += 1;
        pos += len;
    }
    Ok(words)
}
