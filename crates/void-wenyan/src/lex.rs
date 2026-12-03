//! Splits a program into words: strings `「「…」」` or `『…』`, names `「…」`, numerals, `陽` and `陰`, and the
//! keywords of the grammar, the longest first. Whitespace and the pauses `。` and `、` separate words and mean nothing.

use void_stage::RunError;

use crate::numeral;

/// One word of the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Kw(&'static str),
    Num(i64),
    Str(String),
    Name(String),
    Bool(bool),
}

/// A word and the byte offset it starts at.
#[derive(Clone, Debug)]
pub struct Word {
    pub tok: Tok,
    pub at: usize,
}

/// The keywords this interpreter knows (crate docs list the statements they make).
#[rustfmt::skip]
const KEYWORDS: &[&str] = &[
    "吾有", "有", "名之曰", "曰", "書之", "噫", "昔之", "者", "今", "是矣", "加", "減", "乘", "除", "以", "於", "所餘幾何", "夫", "中有陽乎",
    "中無陰乎", "變", "之長", "之", "若非", "或若", "若其然者", "若其不然者", "若", "也", "云云", "為是", "遍", "恆為是", "乃止是遍", "乃止", "凡",
    "中之", "施", "乃得矣", "乃得", "乃歸空無", "欲行是術", "必先得", "乃行是術曰", "是術曰", "是謂", "之術也", "充", "銜", "注曰", "疏曰", "批曰",
    "其", "等於", "不等於", "大於", "小於", "不大於", "不小於", "數", "言", "爻", "列", "術",
];
const PAUSES: [char; 2] = ['。', '、'];
const STRING: (&str, &str) = ("「「", "」」");
const STRING_ALT: (&str, &str) = ("『", "』");
const NAME: (&str, &str) = ("「", "」");
const TRUE: char = '陽';
const FALSE: char = '陰';

/// The words of `src`.
///
/// # Errors
/// `RunError::Program` naming the offset of an unknown word, an unclosed literal or a malformed numeral.
pub fn words(src: &str) -> Result<Vec<Word>, RunError> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = src[at..].chars().next() {
        if c.is_whitespace() || PAUSES.contains(&c) {
            at += c.len_utf8();
            continue;
        }
        let rest = &src[at..];
        let (tok, len) = if let Some(lit) = literal(rest, at)? {
            lit
        } else if let Some(kw) = KEYWORDS
            .iter()
            .filter(|k| rest.starts_with(**k))
            .max_by_key(|k| k.len())
        {
            (Tok::Kw(kw), kw.len())
        } else if numeral::is_numeral(c) {
            let len: usize = rest
                .chars()
                .take_while(|c| numeral::is_numeral(*c))
                .map(char::len_utf8)
                .sum();
            let n = numeral::parse(&rest[..len]).ok_or_else(|| error("numeral", at))?;
            (Tok::Num(n), len)
        } else if c == TRUE || c == FALSE {
            (Tok::Bool(c == TRUE), c.len_utf8())
        } else {
            return Err(error("unknown-word", at));
        };
        out.push(Word { tok, at });
        at += len;
    }
    Ok(out)
}

/// A string or a name at the start of `rest`, with its length in bytes.
fn literal(rest: &str, at: usize) -> Result<Option<(Tok, usize)>, RunError> {
    for (open, close, string) in [
        (STRING.0, STRING.1, true),
        (STRING_ALT.0, STRING_ALT.1, true),
        (NAME.0, NAME.1, false),
    ] {
        if let Some(body) = rest.strip_prefix(open) {
            let end = body.find(close).ok_or_else(|| error("unclosed", at))?;
            let text = body[..end].to_owned();
            let tok = if string { Tok::Str(text) } else { Tok::Name(text) };
            return Ok(Some((tok, open.len() + end + close.len())));
        }
    }
    Ok(None)
}

pub fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}
