//! V1: any text, and a scroll with random edits, is read or refused with a typed error, never a panic, and two
//! reads of one input agree (the reader parses untrusted XML).

use void_stage::{Budget, Interpreter};
use void_svg::Svg;

/// A scroll that reads, the seed every case edits.
const SCROLL: &str = r#"<?xml version="1.0"?>
<!-- a comment -->
<svg xmlns="http://www.w3.org/2000/svg" data-stage="scribe" data-component="formats" data-personality="plain">
  <g data-kind="panel" data-prop-label="message:formats-title" data-prop-size="int:-3" data-prop-ratio="ratio:5/4">
    <g transform="translate(1 2)"><text data-message="formats-svg">words &amp; &#x263A;</text></g>
    <g data-kind="item"><![CDATA[ <ignored> ]]><text data-message="formats-qr"/></g>
  </g>
</svg>
"#;

/// The characters an edit inserts: XML's own, and a few that break it.
const ALPHABET: [char; 16] = [
    '<', '>', '/', '"', '=', '&', ';', '#', '!', '?', '[', ']', 'g', ' ', ':', '\u{0}',
];

/// A fixed-seed xorshift generator, so a failing case reproduces.
struct Gen(u64);

impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }

    /// `seed` with a few random edits at character boundaries: a span deleted, doubled, or a character of
    /// `alphabet` inserted.
    fn mutate(&mut self, seed: &str, alphabet: &[char]) -> String {
        let mut chars: Vec<char> = seed.chars().collect();
        for _ in 0..=self.below(4) {
            let at = self.below(chars.len() + 1);
            let end = (at + self.below(8)).min(chars.len());
            match self.below(3) {
                0 => drop(chars.drain(at..end)),
                1 => {
                    let span: Vec<char> = chars[at..end].to_vec();
                    chars.splice(at..at, span);
                }
                _ => chars.insert(at, alphabet[self.below(alphabet.len())]),
            }
        }
        chars.into_iter().collect()
    }
}

#[test]
fn any_scroll_is_read_or_refused() {
    let mut g = Gen(0x5EED_5C40);
    let mut ran = 0;
    for _ in 0..2000 {
        let text = g.mutate(SCROLL, &ALPHABET);
        let first = Svg.run(text.as_bytes(), b"", Budget::default());
        assert_eq!(first, Svg.run(text.as_bytes(), b"", Budget::default()));
        ran += usize::from(first.is_ok());
    }
    assert!(ran > 0, "no edited input was read: the cases test only refusals");
    for _ in 0..500 {
        let bytes: Vec<u8> = (0..g.below(64)).map(|_| u8::try_from(g.below(256)).unwrap()).collect();
        let _ = Svg.run(&bytes, b"", Budget::default());
    }
}
