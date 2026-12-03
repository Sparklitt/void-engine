//! The round trip, as properties over generated values: reading what was written gives the value back, and
//! writing what was read gives the same bytes. The generator is a fixed-seed xorshift, so a failure reproduces;
//! values reach every row of the spelling table, the characters that need escaping, and the depth budget.

use serde_json::{Map, Value};
use void_sexpr::{from_sexpr, to_sexpr};

/// Generated values per run: enough to hit every branch many times, quick in a debug build.
const CASES: u64 = 2_000;
/// Arrays and objects in a generated value nest at most this deep; the depth limit has its own test.
const MAX_GEN_DEPTH: u32 = 6;
/// Characters a generated string picks from: escapes, controls, ASCII, multi-byte and a delimiter or two.
const ALPHABET: [char; 16] = [
    '"', '\\', '\n', '\0', '\u{7f}', ' ', '(', ')', 'a', 'z', 'Z', '0', 'é', '虚', '☠', '#',
];

struct Gen(u64);

impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u8) -> u8 {
        u8::try_from(self.next() % u64::from(n)).unwrap_or(0)
    }

    fn string(&mut self) -> String {
        let len = self.below(8);
        (0..len).map(|_| ALPHABET[usize::from(self.below(16))]).collect()
    }

    fn integer(&mut self) -> Value {
        let raw = self.next();
        match self.below(4) {
            0 => Value::from(raw),
            #[expect(clippy::cast_possible_wrap, reason = "any i64 bit pattern is a case")]
            1 => Value::from(raw as i64),
            2 => Value::from(self.below(10)),
            _ => Value::from(-i64::from(self.below(10))),
        }
    }

    fn value(&mut self, depth: u32) -> Value {
        let leaf = depth >= MAX_GEN_DEPTH;
        match self.below(if leaf { 5 } else { 7 }) {
            0 => Value::Null,
            1 => Value::Bool(self.below(2) == 0),
            2 | 3 => self.integer(),
            4 => Value::String(self.string()),
            5 => Value::Array((0..self.below(4)).map(|_| self.value(depth + 1)).collect()),
            _ => {
                let mut map = Map::new();
                for _ in 0..self.below(4) {
                    map.insert(self.string(), self.value(depth + 1));
                }
                Value::Object(map)
            }
        }
    }
}

#[test]
fn reading_what_was_written_gives_the_value_and_the_same_bytes() {
    let mut generator = Gen(0x5eed_0f00_0b11_d000);
    for case in 0..CASES {
        let value = generator.value(0);
        let text = to_sexpr(&value).unwrap_or_else(|e| panic!("case {case}: {e}"));
        let back = from_sexpr(&text).unwrap_or_else(|e| panic!("case {case}: {e}"));
        assert_eq!(back, value, "case {case}");
        assert_eq!(to_sexpr(&back).as_ref(), Ok(&text), "case {case}");
    }
}

#[test]
fn the_ir_example_round_trips() {
    let fixture = include_str!("../../void-ir/tests/fixtures/site.json");
    let value: Value = serde_json::from_str(fixture).expect("the fixture is JSON");
    let text = to_sexpr(&value).expect("the IR example writes");
    assert_eq!(from_sexpr(&text), Ok(value));
}
