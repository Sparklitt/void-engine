//! A packrat-free PEG reader for shakespearelang 1.0.0's grammar (`shakespeare.ebnf`, read with `TatSu` 5.6): ordered
//! choice, greedy repetition without backtracking, case ignored, whitespace skipped before every token and rule,
//! and an alphanumeric token refused when a letter or digit follows it (`TatSu`'s name guard). One function per rule.

use crate::ast::{Act, Event, Play, Scene};
use crate::words::CHARACTERS;

mod sentence;

/// Reads a play; on failure, the furthest byte offset the reader reached.
pub fn play(text: &str) -> Result<Play, usize> {
    let mut p = Reader {
        s: text,
        pos: 0,
        far: 0,
    };
    p.ws();
    p.text_before_punctuation();
    p.end_mark().ok_or(p.far)?;
    let mut personae = Vec::new();
    while let Some(persona) = p.attempt(Reader::persona) {
        personae.push(persona);
    }
    let mut acts = Vec::new();
    while let Some(act) = p.attempt(Reader::act) {
        acts.push(act);
    }
    p.ws();
    if p.pos < text.len() {
        return Err(p.far.max(p.pos));
    }
    Ok(Play { personae, acts })
}

struct Reader<'a> {
    s: &'a str,
    pos: usize,
    /// The furthest offset a token was tried at: where a parse error is reported.
    far: usize,
}

/// Python's `str.isspace`: Unicode white space plus the four separators U+001C to U+001F.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

impl Reader<'_> {
    /// Runs `rule`; on failure puts the position back where it was.
    fn attempt<T>(&mut self, rule: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let start = self.pos;
        let got = rule(self);
        if got.is_none() {
            self.pos = start;
        }
        got
    }

    fn rest(&self) -> &str {
        &self.s[self.pos..]
    }

    fn ws(&mut self) {
        let skipped = self.rest().len() - self.rest().trim_start_matches(is_space).len();
        self.pos += skipped;
    }

    /// One token: case ignored, and an alphanumeric token not followed by a letter or digit.
    fn tok(&mut self, token: &str) -> bool {
        let start = self.pos;
        self.ws();
        self.far = self.far.max(self.pos);
        let mut chars = self.rest().char_indices();
        for want in token.chars() {
            match chars.next() {
                Some((_, c)) if c.to_lowercase().eq(want.to_lowercase()) => {}
                _ => {
                    self.pos = start;
                    return false;
                }
            }
        }
        let len = chars.next().map_or(self.rest().len(), |(i, _)| i);
        let guarded = token.starts_with(|c: char| c.is_alphabetic()) && token.chars().all(char::is_alphanumeric);
        if guarded && self.rest()[len..].starts_with(char::is_alphanumeric) {
            self.pos = start;
            return false;
        }
        self.pos += len;
        true
    }

    /// A sequence of tokens, all or none.
    fn toks(&mut self, words: &str) -> bool {
        self.attempt(|p| words.split(' ').all(|w| p.tok(w)).then_some(()))
            .is_some()
    }

    /// The first entry of `list` that matches, by index.
    fn one_of(&mut self, list: &[&str]) -> Option<usize> {
        list.iter().position(|w| self.toks(w))
    }

    fn end_mark(&mut self) -> Option<()> {
        (self.tok("!") || self.tok(".")).then_some(())
    }

    /// `[^!.]*`, after the rule's whitespace.
    fn text_before_punctuation(&mut self) {
        self.ws();
        let len = self.rest().find(['!', '.']).unwrap_or(self.rest().len());
        self.pos += len;
    }

    /// `M{0,4}(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3})`, case ignored: every part may be empty, so the
    /// regex takes each first alternative that matches.
    fn roman_numeral(&mut self) -> String {
        self.ws();
        let start = self.pos;
        self.letters('M', 4);
        for (one, five, ten) in [('C', 'D', 'M'), ('X', 'L', 'C'), ('I', 'V', 'X')] {
            if !(self.pair(one, ten) || self.pair(one, five)) {
                self.letters(five, 1);
                self.letters(one, 3);
            }
        }
        self.s[start..self.pos].to_owned()
    }

    fn letters(&mut self, letter: char, most: usize) {
        for _ in 0..most {
            if !self.rest().starts_with([letter, letter.to_ascii_lowercase()]) {
                return;
            }
            self.pos += 1;
        }
    }

    fn pair(&mut self, a: char, b: char) -> bool {
        let r = self.rest().as_bytes();
        let fits = r.len() >= 2 && r[0].eq_ignore_ascii_case(&(a as u8)) && r[1].eq_ignore_ascii_case(&(b as u8));
        if fits {
            self.pos += 2;
        }
        fits
    }

    fn character(&mut self) -> Option<usize> {
        self.one_of(CHARACTERS)
    }

    fn persona(&mut self) -> Option<(usize, usize)> {
        self.ws();
        let at = self.pos;
        let c = self.character()?;
        self.tok(",").then_some(())?;
        self.text_before_punctuation();
        self.end_mark()?;
        Some((c, at))
    }

    fn act(&mut self) -> Option<Act> {
        self.ws();
        let at = self.pos;
        self.tok("Act").then_some(())?;
        let numeral = self.roman_numeral();
        self.title()?;
        let mut scenes = Vec::new();
        while let Some(scene) = self.attempt(Reader::scene) {
            scenes.push(scene);
        }
        Some(Act { numeral, at, scenes })
    }

    fn scene(&mut self) -> Option<Scene> {
        self.ws();
        let at = self.pos;
        self.tok("Scene").then_some(())?;
        let numeral = self.roman_numeral();
        self.title()?;
        let mut events = Vec::new();
        while let Some(more) = self.attempt(Reader::event) {
            events.extend(more);
        }
        Some(Scene { numeral, at, events })
    }

    /// `":" text "!"|"."` after an act's or scene's numeral.
    fn title(&mut self) -> Option<()> {
        self.tok(":").then_some(())?;
        self.text_before_punctuation();
        self.end_mark()
    }

    /// One event; a line gives one event per sentence.
    fn event(&mut self) -> Option<Vec<(usize, Event)>> {
        self.ws();
        let at = self.pos;
        if let Some(line) = self.attempt(Reader::line) {
            return Some(line);
        }
        let event = self
            .attempt(|p| p.toks("[ A pause ]").then_some(Event::Pause))
            .or_else(|| self.attempt(Reader::entrance))
            .or_else(|| self.attempt(Reader::exit))
            .or_else(|| self.attempt(Reader::exeunt))?;
        Some(vec![(at, event)])
    }

    fn entrance(&mut self) -> Option<Event> {
        self.toks("[ Enter").then_some(())?;
        let list = self.character_list()?;
        self.tok("]").then_some(Event::Enter(list))
    }

    fn exit(&mut self) -> Option<Event> {
        self.toks("[ Exit").then_some(())?;
        let c = self.character()?;
        self.tok("]").then_some(Event::Exit(c))
    }

    fn exeunt(&mut self) -> Option<Event> {
        self.toks("[ Exeunt").then_some(())?;
        let list = self.attempt(Reader::character_list);
        self.tok("]").then_some(Event::Exeunt(list))
    }

    /// `c {"," c}* "and" c | c`.
    fn character_list(&mut self) -> Option<Vec<usize>> {
        let several = self.attempt(|p| {
            let mut list = vec![p.character()?];
            while let Some(c) = p.attempt(|p| p.tok(",").then(|| p.character()).flatten()) {
                list.push(c);
            }
            p.tok("and").then_some(())?;
            list.push(p.character()?);
            Some(list)
        });
        several.or_else(|| self.character().map(|c| vec![c]))
    }

    fn line(&mut self) -> Option<Vec<(usize, Event)>> {
        let speaker = self.character()?;
        self.tok(":").then_some(())?;
        let mut events = Vec::new();
        loop {
            self.ws();
            let at = self.pos;
            let Some((condition, sentence)) = self.attempt(Reader::sentence) else {
                break;
            };
            events.push((
                at,
                Event::Line {
                    speaker,
                    condition,
                    sentence,
                },
            ));
        }
        (!events.is_empty()).then_some(events)
    }
}
