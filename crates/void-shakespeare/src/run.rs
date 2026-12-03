//! Performing a play: the events in order, as shakespearelang 1.0.0's `Play` lays them out (every act's scenes'
//! events in one list) and its `State` keeps the cast.

use crate::ast::{Binary, Comparison, Event, Play, Sentence, Unary, Value};
use crate::constants::run::{CUBE, FLOAT_EXACT, MAX_UTF8, RADIX, ROOT_EXACT};
use crate::words::CHARACTERS;
use void_stage::{Budget, Meter, Ran, RunError};

const SQUARE: u32 = 2;

/// What a character holds.
#[derive(Clone, Default)]
struct Character {
    value: i64,
    stack: Vec<i64>,
}

struct Stage<'a> {
    /// The cast by index into [`CHARACTERS`]; `None` for one the play did not declare.
    cast: Vec<Option<Character>>,
    /// Who is on stage, in the order they entered: "you" is the other one of exactly two.
    on: Vec<usize>,
    truth: bool,
    input: std::iter::Peekable<std::str::Chars<'a>>,
}

/// Runs the play from its first event until the last; `input` is the reader's standard input.
pub fn perform(play: &Play, input: &str, budget: Budget) -> Result<Ran, RunError> {
    let (events, acts) = lay_out(play)?;
    let mut cast = vec![None; CHARACTERS.len()];
    for &(c, at) in &play.personae {
        if cast[c].replace(Character::default()).is_some() {
            return Err(RunError::Program {
                kind: "duplicate-character",
                at: Some(at),
            });
        }
    }
    // Python reads standard input in text mode: every line ending becomes "\n".
    let input = input.replace("\r\n", "\n").replace('\r', "\n");
    let mut stage = Stage {
        cast,
        on: Vec::new(),
        truth: false,
        input: input.chars().peekable(),
    };
    let mut meter = Meter::new(budget);
    let mut pos = 0;
    while let Some((at, event)) = events.get(pos) {
        meter.step()?;
        let fail = |kind| RunError::Program { kind, at: Some(*at) };
        let next = match event {
            Event::Line {
                speaker,
                condition,
                sentence,
            } => {
                stage.on_stage(*speaker).map_err(fail)?;
                if condition.is_some_and(|c| c != stage.truth) {
                    None
                } else {
                    stage
                        .say(*speaker, sentence, &mut meter, &acts, pos)
                        .map_err(|e| match e {
                            Fault::Kind(kind) => fail(kind),
                            Fault::Budget(e) => e,
                        })?
                }
            }
            other => {
                stage.direct(other).map_err(fail)?;
                None
            }
        };
        pos = match next {
            Some(to) if to != pos => to,
            _ => pos + 1,
        };
    }
    Ok(meter.finish())
}

/// Each act's first event and its scenes' first events, by numeral as written.
struct Act {
    start: usize,
    scenes: Vec<(String, usize)>,
}

/// Every event with its byte offset, in the order they are performed.
type Events = Vec<(usize, Event)>;

fn lay_out(play: &Play) -> Result<(Events, Vec<Act>), RunError> {
    let (mut events, mut acts, mut numerals) = (Vec::new(), Vec::<Act>::new(), Vec::new());
    for act in &play.acts {
        if numerals.contains(&&act.numeral) {
            return Err(RunError::Program {
                kind: "duplicate-act",
                at: Some(act.at),
            });
        }
        numerals.push(&act.numeral);
        let start = events.len();
        let mut scenes: Vec<(String, usize)> = Vec::new();
        for scene in &act.scenes {
            if scenes.iter().any(|(n, _)| *n == scene.numeral) {
                return Err(RunError::Program {
                    kind: "duplicate-scene",
                    at: Some(scene.at),
                });
            }
            scenes.push((scene.numeral.clone(), events.len()));
            events.extend(scene.events.iter().cloned());
        }
        acts.push(Act { start, scenes });
    }
    Ok((events, acts))
}

/// Why a sentence failed: a typed error of the play, or a budget.
enum Fault {
    Kind(&'static str),
    Budget(RunError),
}

impl From<&'static str> for Fault {
    fn from(kind: &'static str) -> Self {
        Self::Kind(kind)
    }
}

impl Stage<'_> {
    fn declared(&mut self, c: usize) -> Result<&mut Character, &'static str> {
        self.cast[c].as_mut().ok_or("not-initialized")
    }

    fn on_stage(&mut self, c: usize) -> Result<(), &'static str> {
        self.declared(c)?;
        if self.on.contains(&c) {
            Ok(())
        } else {
            Err("not-on-stage")
        }
    }

    fn opposite(&mut self, speaker: usize) -> Result<usize, &'static str> {
        self.on_stage(speaker)?;
        match self.on.as_slice() {
            [a, b] => Ok(if *a == speaker { *b } else { *a }),
            [_] => Err("talking-to-nobody"),
            _ => Err("ambiguous-you"),
        }
    }

    /// An entrance or exit.
    fn direct(&mut self, event: &Event) -> Result<(), &'static str> {
        match event {
            Event::Enter(list) => {
                for &c in list {
                    self.declared(c)?;
                    if self.on.contains(&c) {
                        return Err("already-on-stage");
                    }
                }
                self.on.extend(list);
            }
            Event::Exit(c) => {
                self.on_stage(*c)?;
                self.on.retain(|o| o != c);
            }
            Event::Exeunt(Some(list)) => {
                for &c in list {
                    self.on_stage(c)?;
                }
                self.on.retain(|o| !list.contains(o));
            }
            Event::Exeunt(None) => self.on.clear(),
            Event::Pause | Event::Line { .. } => {}
        }
        Ok(())
    }

    /// One sentence; `Some(position)` when it jumps.
    fn say(
        &mut self,
        speaker: usize,
        sentence: &Sentence,
        meter: &mut Meter,
        acts: &[Act],
        pos: usize,
    ) -> Result<Option<usize>, Fault> {
        match sentence {
            Sentence::Question(a, comparison, b) => {
                let (a, b) = (self.eval(a, speaker)?, self.eval(b, speaker)?);
                self.truth = match comparison {
                    Comparison::Greater => a > b,
                    Comparison::Less => a < b,
                    Comparison::Equal => a == b,
                };
            }
            Sentence::Goto(numeral) => {
                // The act holding `pos`: the last one starting at or before it, as the reference's `get_act` finds.
                let act = acts.iter().rev().find(|a| a.start <= pos).or(acts.first());
                let to = act
                    .and_then(|a| a.scenes.iter().find(|(n, _)| n == numeral))
                    .ok_or("no-such-scene")?;
                return Ok(Some(to.1));
            }
            Sentence::Assign(v) => {
                let other = self.opposite(speaker)?;
                let v = self.eval(v, speaker)?;
                self.declared(other)?.value = v;
            }
            Sentence::Push(v) => {
                let other = self.opposite(speaker)?;
                let v = self.eval(v, speaker)?;
                self.declared(other)?.stack.push(v);
            }
            Sentence::Pop => {
                let other = self.opposite(speaker)?;
                let other = self.declared(other)?;
                other.value = other.stack.pop().ok_or("empty-stack")?;
            }
            Sentence::OutputNumber | Sentence::OutputChar => {
                let other = self.opposite(speaker)?;
                let v = self.declared(other)?.value;
                let mut buf = [0; MAX_UTF8];
                let bytes = if matches!(sentence, Sentence::OutputNumber) {
                    v.to_string().into_bytes()
                } else {
                    let c = u32::try_from(v)
                        .ok()
                        .and_then(char::from_u32)
                        .ok_or("invalid-character")?;
                    c.encode_utf8(&mut buf).as_bytes().to_vec()
                };
                meter.emit(&bytes).map_err(Fault::Budget)?;
            }
            Sentence::InputNumber => {
                let other = self.opposite(speaker)?;
                let v = self.read_number()?;
                self.declared(other)?.value = v;
            }
            Sentence::InputChar => {
                let other = self.opposite(speaker)?;
                let v = self.input.next().map_or(-1, |c| i64::from(u32::from(c)));
                self.declared(other)?.value = v;
            }
        }
        Ok(None)
    }

    /// `Listen to your heart`: the digits at the head of the input, then one newline if there is one.
    fn read_number(&mut self) -> Result<i64, &'static str> {
        if self.input.peek().is_none() {
            return Err("end-of-input");
        }
        let mut n: Option<i64> = None;
        while let Some(d) = self.input.next_if(char::is_ascii_digit) {
            let digit = i64::from(u32::from(d) - u32::from('0'));
            n = Some(
                n.unwrap_or(0)
                    .checked_mul(RADIX)
                    .and_then(|n| n.checked_add(digit))
                    .ok_or("overflow")?,
            );
        }
        self.input.next_if_eq(&'\n');
        n.ok_or("no-number")
    }

    fn eval(&mut self, v: &Value, speaker: usize) -> Result<i64, &'static str> {
        Ok(match v {
            Value::Me => self.declared(speaker)?.value,
            Value::You => {
                let other = self.opposite(speaker)?;
                self.declared(other)?.value
            }
            Value::Character(c) => self.declared(*c)?.value,
            Value::Nothing => 0,
            Value::Noun { negative, adjectives } => {
                let n = 2_i64.checked_pow(*adjectives).ok_or("overflow")?;
                if *negative { -n } else { n }
            }
            Value::Unary(op, v) => unary(*op, self.eval(v, speaker)?)?,
            Value::Binary(op, a, b) => {
                let a = self.eval(a, speaker)?;
                binary(*op, a, self.eval(b, speaker)?)?
            }
        })
    }
}

fn unary(op: Unary, n: i64) -> Result<i64, &'static str> {
    match op {
        Unary::Cube => n.checked_pow(CUBE).ok_or("overflow"),
        Unary::Square => n.checked_pow(SQUARE).ok_or("overflow"),
        Unary::Twice => n.checked_mul(2).ok_or("overflow"),
        Unary::Factorial if n < 0 => Err("negative-factorial"),
        Unary::Factorial => (2..=n).try_fold(1_i64, i64::checked_mul).ok_or("overflow"),
        Unary::SquareRoot if n < 0 => Err("negative-root"),
        Unary::SquareRoot if n >= ROOT_EXACT => Err("inexact"),
        Unary::SquareRoot => Ok(n.isqrt()),
    }
}

fn binary(op: Binary, a: i64, b: i64) -> Result<i64, &'static str> {
    match op {
        Binary::Difference => a.checked_sub(b).ok_or("overflow"),
        Binary::Product => a.checked_mul(b).ok_or("overflow"),
        Binary::Sum => a.checked_add(b).ok_or("overflow"),
        Binary::Quotient | Binary::Remainder if b == 0 => Err("division-by-zero"),
        Binary::Quotient | Binary::Remainder if a.unsigned_abs() >= FLOAT_EXACT || b.unsigned_abs() >= FLOAT_EXACT => {
            Err("inexact")
        }
        // Truncated, as the reference's int(a / b) and math.fmod are.
        Binary::Quotient => Ok(a / b),
        Binary::Remainder => Ok(a % b),
    }
}
