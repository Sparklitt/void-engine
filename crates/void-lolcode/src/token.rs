//! Lexemes to tokens, as lci 0.11.2's `tokenizeLexemes` reads them: a string, a number, a TROOF, a newline, the
//! first keyword of [`KEYWORDS`] whose words match the next lexemes whole, else an identifier. Leading and repeated
//! newlines are dropped. An integer C's `%lli` would read in octal or not at all is refused.

use void_stage::RunError;

use crate::lex::{END, Lexeme, NEWLINE, error};

/// A keyword, by lci's token type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kw {
    It,
    ItzLiekA,
    Noob,
    Numbr,
    Numbar,
    Troof,
    Yarn,
    Bukkit,
    Hai,
    Kthxbye,
    HasA,
    ItzA,
    Itz,
    RNoob,
    R,
    AnYr,
    An,
    SumOf,
    DiffOf,
    ProduktOf,
    QuoshuntOf,
    ModOf,
    BiggrOf,
    SmallrOf,
    BothOf,
    EitherOf,
    WonOf,
    Not,
    Mkay,
    AllOf,
    AnyOf,
    BothSaem,
    Diffrint,
    Maek,
    A,
    IsNowA,
    Visible,
    Smoosh,
    Bang,
    Gimmeh,
    ORly,
    YaRly,
    Mebbe,
    NoWai,
    Oic,
    Wtf,
    Omg,
    Omgwtf,
    Gtfo,
    ImInYr,
    Uppin,
    Nerfin,
    Yr,
    Til,
    Wile,
    ImOuttaYr,
    HowIz,
    Iz,
    IfUSaySo,
    FoundYr,
    Srs,
    ApostropheZ,
    OHaiIm,
    ImLiek,
    Kthx,
    IDuz,
    CanHas,
    Question,
}

/// lci's keyword table, in its order: the first entry whose words match wins (`ITZ LIEK A` before `ITZ A`).
const KEYWORDS: &[(&str, Kw)] = &[
    ("IT", Kw::It),
    ("ITZ LIEK A", Kw::ItzLiekA),
    ("NOOB", Kw::Noob),
    ("NUMBR", Kw::Numbr),
    ("NUMBAR", Kw::Numbar),
    ("TROOF", Kw::Troof),
    ("YARN", Kw::Yarn),
    ("BUKKIT", Kw::Bukkit),
    ("HAI", Kw::Hai),
    ("KTHXBYE", Kw::Kthxbye),
    ("HAS A", Kw::HasA),
    ("ITZ A", Kw::ItzA),
    ("ITZ", Kw::Itz),
    ("R NOOB", Kw::RNoob),
    ("R", Kw::R),
    ("AN YR", Kw::AnYr),
    ("AN", Kw::An),
    ("SUM OF", Kw::SumOf),
    ("DIFF OF", Kw::DiffOf),
    ("PRODUKT OF", Kw::ProduktOf),
    ("QUOSHUNT OF", Kw::QuoshuntOf),
    ("MOD OF", Kw::ModOf),
    ("BIGGR OF", Kw::BiggrOf),
    ("SMALLR OF", Kw::SmallrOf),
    ("BOTH OF", Kw::BothOf),
    ("EITHER OF", Kw::EitherOf),
    ("WON OF", Kw::WonOf),
    ("NOT", Kw::Not),
    ("MKAY", Kw::Mkay),
    ("ALL OF", Kw::AllOf),
    ("ANY OF", Kw::AnyOf),
    ("BOTH SAEM", Kw::BothSaem),
    ("DIFFRINT", Kw::Diffrint),
    ("MAEK", Kw::Maek),
    ("A", Kw::A),
    ("IS NOW A", Kw::IsNowA),
    ("VISIBLE", Kw::Visible),
    ("SMOOSH", Kw::Smoosh),
    ("!", Kw::Bang),
    ("GIMMEH", Kw::Gimmeh),
    ("O RLY", Kw::ORly),
    ("YA RLY", Kw::YaRly),
    ("MEBBE", Kw::Mebbe),
    ("NO WAI", Kw::NoWai),
    ("OIC", Kw::Oic),
    ("WTF", Kw::Wtf),
    ("OMG", Kw::Omg),
    ("OMGWTF", Kw::Omgwtf),
    ("GTFO", Kw::Gtfo),
    ("IM IN YR", Kw::ImInYr),
    ("UPPIN", Kw::Uppin),
    ("NERFIN", Kw::Nerfin),
    ("YR", Kw::Yr),
    ("TIL", Kw::Til),
    ("WILE", Kw::Wile),
    ("IM OUTTA YR", Kw::ImOuttaYr),
    ("HOW IZ", Kw::HowIz),
    ("IZ", Kw::Iz),
    ("IF U SAY SO", Kw::IfUSaySo),
    ("FOUND YR", Kw::FoundYr),
    ("SRS", Kw::Srs),
    ("'Z", Kw::ApostropheZ),
    ("O HAI IM", Kw::OHaiIm),
    ("IM LIEK", Kw::ImLiek),
    ("KTHX", Kw::Kthx),
    ("I DUZ", Kw::IDuz),
    ("CAN HAS", Kw::CanHas),
    ("?", Kw::Question),
];

/// What a token is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok<'s> {
    Numbr(i64),
    /// A NUMBAR literal: only `HAI` may be followed by one (its version); anywhere else it is refused.
    Numbar,
    /// A string's bytes between its quotes, escapes and interpolations still in (lci expands them when it reads).
    Yarn(&'s [u8]),
    Troof(bool),
    Ident(&'s [u8]),
    Kw(Kw),
    Newline,
    End,
}

/// A token and the offset of its first byte.
#[derive(Clone, Debug)]
pub struct Token<'s> {
    pub tok: Tok<'s>,
    pub at: usize,
}

pub fn tokens<'s>(lexemes: &[Lexeme<'s>]) -> Result<Vec<Token<'s>>, RunError> {
    let mut out: Vec<Token<'s>> = Vec::new();
    let mut n = 0;
    while let Some(l) = lexemes.get(n) {
        let (tok, used) = token(lexemes, n)?;
        n += used;
        if tok == Tok::Newline && out.last().is_none_or(|t| t.tok == Tok::Newline) {
            continue;
        }
        out.push(Token { tok, at: l.at });
    }
    Ok(out)
}

/// The token at lexeme `n` and how many lexemes it takes.
fn token<'s>(lexemes: &[Lexeme<'s>], n: usize) -> Result<(Tok<'s>, usize), RunError> {
    let Lexeme { image, at } = lexemes[n];
    if image.len() >= 2 && image.starts_with(b"\"") && image.ends_with(b"\"") {
        return Ok((Tok::Yarn(&image[1..image.len() - 1]), 1));
    }
    if float(image) {
        return Ok((Tok::Numbar, 1));
    }
    if integer(image) {
        return numbr(image)
            .map(|v| (Tok::Numbr(v), 1))
            .ok_or_else(|| error("numbr-literal", at));
    }
    match image {
        b"FAIL" => return Ok((Tok::Troof(false), 1)),
        b"WIN" => return Ok((Tok::Troof(true), 1)),
        NEWLINE => return Ok((Tok::Newline, 1)),
        _ => {}
    }
    if let Some((kw, used)) = keyword(lexemes, n) {
        return Ok((Tok::Kw(kw), used));
    }
    if identifier(image) {
        return Ok((Tok::Ident(image), 1));
    }
    if image == END {
        return Ok((Tok::End, 1));
    }
    Err(error("unknown-token", at))
}

fn keyword(lexemes: &[Lexeme<'_>], n: usize) -> Option<(Kw, usize)> {
    KEYWORDS.iter().find_map(|&(words, kw)| {
        let count = words.split(' ').count();
        let matched = words
            .split(' ')
            .zip(lexemes.get(n..n + count)?)
            .all(|(w, l)| w.as_bytes() == l.image);
        matched.then_some((kw, count))
    })
}

/// lci's `isFloat`: a sign or digit, digits, a point, digits.
fn float(s: &[u8]) -> bool {
    let Some((&first, rest)) = s.split_first() else {
        return false;
    };
    if first != b'-' && !first.is_ascii_digit() {
        return false;
    }
    let rest = &rest[rest.iter().take_while(|b| b.is_ascii_digit()).count()..];
    rest.strip_prefix(b".")
        .is_some_and(|r| r.iter().all(u8::is_ascii_digit))
}

/// lci's `isInteger`: `-` or a non-zero digit or a lone `0`, then digits.
fn integer(s: &[u8]) -> bool {
    match s.split_first() {
        Some((b'-' | b'1'..=b'9', rest)) => rest.iter().all(u8::is_ascii_digit),
        Some((b'0', rest)) => rest.is_empty(),
        _ => false,
    }
}

/// The value of a decimal integer `-?(0|[1-9][0-9]*)` that fits 64 bits; anything else `%lli` would read another
/// way (a leading zero is octal, a lone `-` is nothing).
pub fn numbr(s: &[u8]) -> Option<i64> {
    let (negative, digits) = match s.strip_prefix(b"-") {
        Some(d) => (true, d),
        None => (false, s),
    };
    let plain = digits == b"0" || digits.first().is_some_and(|d| (b'1'..=b'9').contains(d));
    if !plain || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    digits.iter().try_fold(0i64, |acc, d| {
        let acc = acc.checked_mul(10)?;
        let d = i64::from(d - b'0');
        if negative {
            acc.checked_sub(d)
        } else {
            acc.checked_add(d)
        }
    })
}

/// lci's `isIdentifier`: a letter, then letters, digits and underscores.
fn identifier(s: &[u8]) -> bool {
    s.first().is_some_and(u8::is_ascii_alphabetic) && s.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}
