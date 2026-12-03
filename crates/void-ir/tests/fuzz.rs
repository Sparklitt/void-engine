//! V3: the IR's parsers (a site's JSON, ratios, colours, ids) read or refuse any input, never panic, and what
//! they accept is written back to the same spelling.

use void_ir::{Id, Ratio, Rgb, Site};

/// A site the parser reads, the seed the JSON cases edit.
const SITE: &str = include_str!("fixtures/site.json");

/// The characters an edit inserts: JSON's own, digits, and the IR values' separators.
const ALPHABET: [char; 16] = [
    '{', '}', '[', ']', '"', ':', ',', '/', '#', '-', '0', '7', 'f', 'a', ' ', '\\',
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
fn any_site_json_is_read_or_refused() {
    let mut g = Gen(0x5EED_0012);
    let mut read = 0;
    for _ in 0..1000 {
        let text = g.mutate(SITE, &ALPHABET);
        if let Ok(site) = serde_json::from_str::<Site>(&text) {
            let again: Site = serde_json::from_str(&serde_json::to_string(&site).unwrap()).unwrap();
            assert_eq!(again, site);
            read += 1;
        }
    }
    assert!(read > 0, "no edited site was read: the cases test only refusals");
}

#[test]
fn values_read_back_as_written() {
    let mut g = Gen(0x5EED_7A10);
    for _ in 0..3000 {
        let text = g.mutate("5/4", &ALPHABET);
        if let Ok(r) = Ratio::parse(&text) {
            assert_eq!(Ratio::parse(&format!("{}/{}", r.num(), r.den())), Ok(r));
        }
        let text = g.mutate("#a0f07f", &ALPHABET);
        if let Ok(c) = Rgb::parse(&text) {
            assert_eq!(Rgb::parse(&String::from(c)), Ok(c));
        }
        let text = g.mutate("home-page", &ALPHABET);
        if let Ok(id) = Id::new(&text) {
            assert_eq!(id.as_str(), text);
        }
    }
}
