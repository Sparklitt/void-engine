//! Bytes to tokens as C-INTERCAL 0.34's flex scanner (`lexer.l`) makes them: the longest match wins, keywords may
//! have blanks between their words, a number may have blanks between its digits, `!` is a spark and a spot.

use crate::constants::lex::{CHANCE_LIMIT, NON_ASCII, RADIX};

/// A unary operator: `&`, `V`, `?`; `Other` is one C-INTERCAL knows and this interpreter does not (`@`, `^`, `|`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unary {
    And,
    Or,
    Xor,
    Other,
}

/// A keyword that starts or shapes a statement body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Word {
    Forget,
    Resume,
    Stash,
    Retrieve,
    Ignore,
    Remember,
    Abstain,
    Reinstate,
    ReadOut,
    WriteIn,
    Next,
    From,
    GiveUp,
    /// A keyword of C-INTERCAL's extensions this interpreter does not run (computed `COME FROM`, `NEXT FROM`,
    /// `CREATE`, `WHILE`, `PIN`, the threading statements).
    Unsupported,
}

/// What a gerund names: the statements `ABSTAIN FROM` and `REINSTATE` act on by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Gerund {
    Calculating,
    Nexting,
    Forgetting,
    Resuming,
    Stashing,
    Retrieving,
    Ignoring,
    Remembering,
    Abstaining,
    Reinstating,
    ReadingOut,
    WritingIn,
    ComingFrom,
    /// A gerund of an extension (`COMMENTING`, `PINNING`, `NEXTING FROM`, `LOOPING`, ...).
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tok {
    Number(u64),
    Spot,
    TwoSpot,
    Tail,
    Hybrid,
    Mesh,
    Mingle,
    Select,
    Unary(Unary),
    Spark,
    Ears,
    Label(u64),
    /// `DO`, `PLEASE`, `PLEASE DO` and their Latin: a statement starts.
    Do {
        polite: bool,
    },
    /// `MAYBE` (multithreading, not run here).
    Maybe,
    Not,
    /// `ONCE` and `AGAIN` (extensions, not run here).
    OnceAgain,
    Chance(u64),
    Sub,
    By,
    Gets,
    Gerund(Gerund),
    Word(Word),
    /// `COME FROM (label)`.
    ComeFrom(u64),
    Plus,
    /// Any other character: a letter, a lowercase letter, punctuation C-INTERCAL has no use for.
    Other,
}

/// What a keyword pattern produces; `Labelled` ones are followed by `(label)` in the same token.
#[derive(Clone, Copy)]
enum Kind {
    Plain(Tok),
    ComeFromLabel,
    UnsupportedLabelled,
}

/// The keywords of `lexer.l`, English and Latin; a space stands for any run of blanks, none included.
const KEYWORDS: &[(&str, Kind)] = {
    use Gerund as G;
    use Kind::{Plain as P, UnsupportedLabelled as UL};
    use Tok::{Gerund as Ge, Word as W};
    use Word as Wd;
    &[
        ("DO", P(Tok::Do { polite: false })),
        ("FAC", P(Tok::Do { polite: false })),
        ("PLEASE", P(Tok::Do { polite: true })),
        ("PLACET", P(Tok::Do { polite: true })),
        ("PLEASE DO", P(Tok::Do { polite: true })),
        ("PLACET FACERE", P(Tok::Do { polite: true })),
        ("MAYBE", P(Tok::Maybe)),
        ("MAYBE DO", P(Tok::Maybe)),
        ("MAYBE PLEASE", P(Tok::Maybe)),
        ("MAYBE PLEASE DO", P(Tok::Maybe)),
        ("NOT", P(Tok::Not)),
        ("N'T", P(Tok::Not)),
        ("NON", P(Tok::Not)),
        ("ONCE", P(Tok::OnceAgain)),
        ("QUONDAM", P(Tok::OnceAgain)),
        ("AGAIN", P(Tok::OnceAgain)),
        ("ITERUM", P(Tok::OnceAgain)),
        ("SUB", P(Tok::Sub)),
        ("MULTIPLICATUS A", P(Tok::By)),
        ("BY", P(Tok::By)),
        ("CALCULANDUM", P(Ge(G::Calculating))),
        ("CALCULATING", P(Ge(G::Calculating))),
        ("ALIENERE", P(W(Wd::Forget))),
        ("FORGET", P(W(Wd::Forget))),
        ("ALIENENDUM", P(Ge(G::Forgetting))),
        ("FORGETTING", P(Ge(G::Forgetting))),
        ("RECOLERE", P(W(Wd::Resume))),
        ("RESUME", P(W(Wd::Resume))),
        ("RECOLERENDUM", P(Ge(G::Resuming))),
        ("RESUMING", P(Ge(G::Resuming))),
        ("EXUERE", P(W(Wd::Stash))),
        ("STASH", P(W(Wd::Stash))),
        ("EXUENDUM", P(Ge(G::Stashing))),
        ("STASHING", P(Ge(G::Stashing))),
        ("INUERE", P(W(Wd::Retrieve))),
        ("RETRIEVE", P(W(Wd::Retrieve))),
        ("INUENDUM", P(Ge(G::Retrieving))),
        ("RETRIEVING", P(Ge(G::Retrieving))),
        ("DISSIMULARE", P(W(Wd::Ignore))),
        ("IGNORE", P(W(Wd::Ignore))),
        ("DISSIMULANDUM", P(Ge(G::Ignoring))),
        ("IGNORING", P(Ge(G::Ignoring))),
        ("MEMINISSE", P(W(Wd::Remember))),
        ("REMEMBER", P(W(Wd::Remember))),
        ("MEMINISSENDUM", P(Ge(G::Remembering))),
        ("REMEMBERING", P(Ge(G::Remembering))),
        ("ABSTINERE", P(W(Wd::Abstain))),
        ("ABSTAIN", P(W(Wd::Abstain))),
        ("ABSTINENDUM", P(Ge(G::Abstaining))),
        ("ABSTAINING", P(Ge(G::Abstaining))),
        ("REINSTARE", P(W(Wd::Reinstate))),
        ("REINSTATE", P(W(Wd::Reinstate))),
        ("REINSTATANDUM", P(Ge(G::Reinstating))),
        ("REINSTATING", P(Ge(G::Reinstating))),
        ("LEGERE EX", P(W(Wd::ReadOut))),
        ("READ OUT", P(W(Wd::ReadOut))),
        ("LEGENDUM", P(Ge(G::ReadingOut))),
        ("READING OUT", P(Ge(G::ReadingOut))),
        ("SCRIBERE IN", P(W(Wd::WriteIn))),
        ("WRITE IN", P(W(Wd::WriteIn))),
        ("SCRIBENDUM", P(Ge(G::WritingIn))),
        ("WRITING IN", P(Ge(G::WritingIn))),
        ("COMMEMERO", P(Ge(G::Unsupported))),
        ("COMMENTS", P(Ge(G::Unsupported))),
        ("COMMENTING", P(Ge(G::Unsupported))),
        ("COMMENT", P(Ge(G::Unsupported))),
        ("PIN", P(W(Wd::Unsupported))),
        ("PINNING", P(Ge(G::Unsupported))),
        ("DEINDERE A", UL),
        ("NEXT FROM", UL),
        ("DEINDERE A", P(W(Wd::Unsupported))),
        ("NEXT FROM", P(W(Wd::Unsupported))),
        ("DEINDENDUM", P(Ge(G::Unsupported))),
        ("NEXTING FROM", P(Ge(G::Unsupported))),
        ("ADVENIRE DE", Kind::ComeFromLabel),
        ("COME FROM", Kind::ComeFromLabel),
        ("ADVENIRE DE", P(W(Wd::Unsupported))),
        ("COME FROM", P(W(Wd::Unsupported))),
        ("ADVENENDUM", P(Ge(G::ComingFrom))),
        ("COMING FROM", P(Ge(G::ComingFrom))),
        ("DEINDE", P(W(Wd::Next))),
        ("NEXT", P(W(Wd::Next))),
        ("PROXIMANDUM", P(Ge(G::Nexting))),
        ("NEXTING", P(Ge(G::Nexting))),
        ("FROM", P(W(Wd::From))),
        ("CONCEDERE", P(W(Wd::GiveUp))),
        ("DESPERARE", P(W(Wd::GiveUp))),
        ("GIVE UP", P(W(Wd::GiveUp))),
        ("CONOR ITERUM", P(W(Wd::Unsupported))),
        ("TRY AGAIN", P(W(Wd::Unsupported))),
        ("WHILE", P(W(Wd::Unsupported))),
        ("WHILING", P(Ge(G::Unsupported))),
        ("LOOPING", P(Ge(G::Unsupported))),
        ("TRYING AGAIN", P(Ge(G::Unsupported))),
        ("GO BACK", P(W(Wd::Unsupported))),
        ("REDIRE", P(W(Wd::Unsupported))),
        ("GOING BACK", P(Ge(G::Unsupported))),
        ("REDENDUM", P(Ge(G::Unsupported))),
        ("GO AHEAD", P(W(Wd::Unsupported))),
        ("GRASSOR", P(W(Wd::Unsupported))),
        ("GOING AHEAD", P(Ge(G::Unsupported))),
        ("CREATE", UL),
        ("CONFICE", UL),
        ("CREATE", P(W(Wd::Unsupported))),
        ("CONFICE", P(W(Wd::Unsupported))),
        ("CREATING", P(Ge(G::Unsupported))),
        ("CREATION", P(Ge(G::Unsupported))),
        ("CONFICENDUM", P(Ge(G::Unsupported))),
    ]
};

/// The non-ASCII spellings `lexer.l` knows: currency signs for mingle (Latin-1 and UTF-8), yen and `∀` for XOR, `¬`
/// for NOT. Longer sequences first, so a UTF-8 sign is not read as its Latin-1 bytes.
const SYMBOLS: &[(&[u8], Tok)] = &[
    (b"\xe2\x82\xa0", Tok::Mingle),
    (b"\xe2\x82\xa1", Tok::Mingle),
    (b"\xe2\x82\xa2", Tok::Mingle),
    (b"\xe2\x82\xa3", Tok::Mingle),
    (b"\xe2\x82\xa4", Tok::Mingle),
    (b"\xe2\x82\xa5", Tok::Mingle),
    (b"\xe2\x82\xa6", Tok::Mingle),
    (b"\xe2\x82\xa7", Tok::Mingle),
    (b"\xe2\x82\xa8", Tok::Mingle),
    (b"\xe2\x82\xa9", Tok::Mingle),
    (b"\xe2\x82\xaa", Tok::Mingle),
    (b"\xe2\x82\xab", Tok::Mingle),
    (b"\xe2\x82\xac", Tok::Mingle),
    (b"\xe0\xa7\xb2", Tok::Mingle),
    (b"\xe0\xa7\xb3", Tok::Mingle),
    (b"\xe0\xb8\xbf", Tok::Mingle),
    (b"\xe2\x88\x80", Tok::Unary(Unary::Xor)),
    (b"\xc2\xa2", Tok::Mingle),
    (b"\xc2\xa3", Tok::Mingle),
    (b"\xc2\xa4", Tok::Mingle),
    (b"\xbd", Tok::Mingle),
    (b"\xa2", Tok::Mingle),
    (b"\xa3", Tok::Mingle),
    (b"\xa4", Tok::Mingle),
    (b"\xa5", Tok::Unary(Unary::Xor)),
    (b"\xbe", Tok::Unary(Unary::Xor)),
    (b"\xaa", Tok::Not),
    (b"\xac", Tok::Not),
];

/// A token and the byte offset where it starts.
pub(crate) type Spanned = (Tok, usize);

/// The blanks `{W}` skips: space, tab, line feed (a carriage return is dropped, as C-INTERCAL's reader drops one).
fn blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

struct Scanner<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Scanner<'_> {
    fn skip_blanks(&self, mut at: usize) -> usize {
        while self.src.get(at).copied().is_some_and(blank) {
            at += 1;
        }
        at
    }

    /// `{D}`: a digit, then digits and blanks; the value of its digits (saturating) and where it ends.
    fn number(&self, at: usize) -> Option<(u64, usize)> {
        if !self.src.get(at)?.is_ascii_digit() {
            return None;
        }
        let (mut value, mut end) = (0u64, at);
        while let Some(&b) = self.src.get(end) {
            if b.is_ascii_digit() {
                value = value.saturating_mul(RADIX).saturating_add(u64::from(b - b'0'));
            } else if !blank(b) {
                break;
            }
            end += 1;
        }
        Some((value, end))
    }

    /// `\({W}{D}\)` at `at`: the label and where it ends.
    fn label(&self, at: usize) -> Option<(u64, usize)> {
        if self.src.get(at) != Some(&b'(') {
            return None;
        }
        let (value, end) = self.number(self.skip_blanks(at + 1))?;
        (self.src.get(end) == Some(&b')')).then_some((value, end + 1))
    }

    /// Where `pattern` ends if it matches at `at` (a space in it matches any run of blanks).
    fn keyword(&self, pattern: &str, mut at: usize) -> Option<usize> {
        for &p in pattern.as_bytes() {
            if p == b' ' {
                at = self.skip_blanks(at);
            } else if self.src.get(at) == Some(&p) {
                at += 1;
            } else {
                return None;
            }
        }
        Some(at)
    }

    /// The longest keyword at the cursor.
    fn longest_keyword(&self) -> Option<(Tok, usize)> {
        let mut best: Option<(Tok, usize)> = None;
        for &(pattern, kind) in KEYWORDS {
            let Some(end) = self.keyword(pattern, self.pos) else {
                continue;
            };
            let found = match kind {
                Kind::Plain(tok) => Some((tok, end)),
                Kind::ComeFromLabel => self
                    .label(self.skip_blanks(end))
                    .map(|(label, end)| (Tok::ComeFrom(label), end)),
                Kind::UnsupportedLabelled => self
                    .label(self.skip_blanks(end))
                    .map(|(_, end)| (Tok::Word(Word::Unsupported), end)),
            };
            if let Some((tok, end)) = found
                && best.is_none_or(|(_, e)| end > e)
            {
                best = Some((tok, end));
            }
        }
        best
    }

    /// One token at the cursor (not a blank) and where it ends; `!` gives two.
    fn token(&self) -> Result<(Tok, usize), &'static str> {
        let b = self.src[self.pos];
        let next = self.pos + 1;
        let single = |tok| Ok((tok, next));
        match b {
            b'0'..=b'9' => {
                let after = self.skip_blanks(next);
                if (b'2'..=b'5').contains(&b) && self.src.get(after) == Some(&b'@') {
                    return Ok((Tok::Unary(Unary::Other), after + 1));
                }
                let (value, end) = self.number(self.pos).unwrap_or((0, next));
                Ok((Tok::Number(value), end))
            }
            b'(' => Ok(self
                .label(self.pos)
                .map_or((Tok::Other, next), |(l, end)| (Tok::Label(l), end))),
            b'%' => match self.number(self.skip_blanks(next)) {
                Some((n, end)) if (1..CHANCE_LIMIT).contains(&n) => Ok((Tok::Chance(n), end)),
                Some(_) => Err("chance-range"),
                None => single(Tok::Other),
            },
            b'<' if self.src.get(next) == Some(&b'-') => Ok((Tok::Gets, next + 1)),
            b'.' => single(Tok::Spot),
            b':' => single(Tok::TwoSpot),
            b',' => single(Tok::Tail),
            b';' => single(Tok::Hybrid),
            b'#' => single(Tok::Mesh),
            b'$' => single(Tok::Mingle),
            NON_ASCII.. => Ok(SYMBOLS
                .iter()
                .find(|(bytes, _)| self.src[self.pos..].starts_with(bytes))
                .map_or((Tok::Other, next), |(bytes, tok)| (*tok, self.pos + bytes.len()))),
            b'~' => single(Tok::Select),
            b'&' => single(Tok::Unary(Unary::And)),
            b'?' => single(Tok::Unary(Unary::Xor)),
            b'@' | b'^' | b'|' => single(Tok::Unary(Unary::Other)),
            b'\'' => single(Tok::Spark),
            b'"' => single(Tok::Ears),
            b'+' => single(Tok::Plus),
            b'A'..=b'Z' => Ok(self.longest_keyword().unwrap_or(if b == b'V' {
                (Tok::Unary(Unary::Or), next)
            } else {
                (Tok::Other, next)
            })),
            _ => single(Tok::Other),
        }
    }
}

/// Every token of a program.
///
/// # Errors
/// The byte offset of a `%` chance C-INTERCAL's scanner refuses.
pub(crate) fn tokens(src: &[u8]) -> Result<Vec<Spanned>, (&'static str, usize)> {
    let mut s = Scanner { src, pos: 0 };
    let mut out = Vec::new();
    loop {
        s.pos = s.skip_blanks(s.pos);
        if s.pos >= src.len() {
            return Ok(out);
        }
        if src[s.pos] == b'!' {
            out.extend([(Tok::Spark, s.pos), (Tok::Spot, s.pos)]);
            s.pos += 1;
            continue;
        }
        let (tok, end) = s.token().map_err(|kind| (kind, s.pos))?;
        out.push((tok, s.pos));
        s.pos = end;
    }
}
