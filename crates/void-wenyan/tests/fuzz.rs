//! V2: a published program with random edits runs, stops at the budget or is refused with a typed error, never a
//! panic, and two runs of one program agree (the parser reads untrusted source).

use void_stage::{Budget, Interpreter};
use void_wenyan::Wenyan;

/// The published programs every case edits.
const SEEDS: [&str; 3] = [
    include_str!("samples/collatz.wy"),
    include_str!("samples/fizzbuzz.wy"),
    include_str!("samples/factorial.wy"),
];

/// The characters an edit inserts: Wenyan's punctuation, numerals and keywords' first characters.
const ALPHABET: [char; 16] = [
    '。', '「', '」', '曰', '一', '二', '十', '百', '零', '吾', '有', '數', '若', '者', '也', '\n',
];

/// A small budget, so an edit that loops stops quickly.
const SMALL: Budget = Budget {
    steps: 10_000,
    output_bytes: 4096,
};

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
fn any_edited_program_runs_stops_or_is_refused() {
    let mut g = Gen(0x5EED_3E11);
    let mut ran = 0;
    for _ in 0..1500 {
        let seed = SEEDS[g.below(SEEDS.len())];
        let text = g.mutate(seed, &ALPHABET);
        let first = Wenyan.run(text.as_bytes(), b"", SMALL);
        assert_eq!(first, Wenyan.run(text.as_bytes(), b"", SMALL));
        ran += usize::from(first.is_ok());
    }
    assert!(ran > 0, "no edited program ran: the cases test only refusals");
}
