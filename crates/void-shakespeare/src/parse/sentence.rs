//! The sentences of a line and the values they compute, rules of the same grammar.

use super::Reader;
use crate::ast::{Binary, Comparison, Sentence, Unary, Value};
use crate::words::{
    NEGATIVE_ADJECTIVES, NEGATIVE_NOUNS, NEUTRAL_ADJECTIVES, NEUTRAL_NOUNS, POSITIVE_ADJECTIVES, POSITIVE_NOUNS,
};

impl Reader<'_> {
    pub(super) fn sentence(&mut self) -> Option<(Option<bool>, Sentence)> {
        let condition = if self.toks("If not ,") {
            Some(false)
        } else if self.toks("If so ,") {
            Some(true)
        } else {
            None
        };
        let sentence = self
            .attempt(Reader::question)
            .or_else(|| self.attempt(Reader::assignment))
            .or_else(|| self.attempt(Reader::goto))
            .or_else(|| self.attempt(Reader::output))
            .or_else(|| self.attempt(Reader::input))
            .or_else(|| self.attempt(Reader::push))
            .or_else(|| self.attempt(Reader::pop))?;
        Some((condition, sentence))
    }

    fn be(&mut self) -> bool {
        self.one_of(&["am", "are", "art", "be", "is"]).is_some()
    }

    fn question(&mut self) -> Option<Sentence> {
        self.be().then_some(())?;
        let first = self.value()?;
        let comparison = self.comparative()?;
        let second = self.value()?;
        self.tok("?").then_some(Sentence::Question(first, comparison, second))
    }

    /// Positive, neutral, then negative, as the grammar orders them.
    fn comparative(&mut self) -> Option<Comparison> {
        let positive = |p: &mut Self| {
            let word = p
                .one_of(&["better", "bigger", "fresher", "friendlier", "nicer", "jollier"])
                .is_some()
                || p.attempt(|p| (p.tok("more") && p.one_of(POSITIVE_ADJECTIVES).is_some()).then_some(()))
                    .is_some();
            (word && p.tok("than")).then_some(Comparison::Greater)
        };
        let neutral = |p: &mut Self| (p.tok("as") && p.any_adjective() && p.tok("as")).then_some(Comparison::Equal);
        let negative = |p: &mut Self| {
            let word = p.one_of(&["punier", "smaller", "worse"]).is_some()
                || p.attempt(|p| (p.tok("more") && p.one_of(NEGATIVE_ADJECTIVES).is_some()).then_some(()))
                    .is_some();
            (word && p.tok("than")).then_some(Comparison::Less)
        };
        self.attempt(positive)
            .or_else(|| self.attempt(neutral))
            .or_else(|| self.attempt(negative))
    }

    /// `negative_adjective | positive_or_neutral_adjective`.
    fn any_adjective(&mut self) -> bool {
        self.one_of(NEGATIVE_ADJECTIVES).is_some()
            || self.one_of(POSITIVE_ADJECTIVES).is_some()
            || self.one_of(NEUTRAL_ADJECTIVES).is_some()
    }

    fn assignment(&mut self) -> Option<Sentence> {
        self.one_of(&["thee", "thou", "you"])?;
        self.attempt(|p| p.be().then_some(()));
        self.attempt(|p| {
            p.tok("as").then_some(())?;
            p.attempt(|p| (p.any_adjective() && p.tok("as")).then_some(()));
            Some(())
        });
        let value = self.value()?;
        self.end_mark().map(|()| Sentence::Assign(value))
    }

    fn goto(&mut self) -> Option<Sentence> {
        self.one_of(&["Let us", "We shall", "We must"])?;
        self.one_of(&["proceed to", "return to"])?;
        self.tok("scene").then_some(())?;
        let numeral = self.roman_numeral();
        self.end_mark().map(|()| Sentence::Goto(numeral))
    }

    fn second_person_possessive(&mut self) -> bool {
        self.one_of(&["thine", "thy", "your"]).is_some()
    }

    fn output(&mut self) -> Option<Sentence> {
        let number = |p: &mut Self| {
            (p.tok("open") && p.second_person_possessive() && p.tok("heart")).then_some(Sentence::OutputNumber)
        };
        let char = |p: &mut Self| {
            (p.tok("speak") && p.second_person_possessive() && p.tok("mind")).then_some(Sentence::OutputChar)
        };
        let s = self.attempt(number).or_else(|| self.attempt(char))?;
        self.end_mark().map(|()| s)
    }

    fn input(&mut self) -> Option<Sentence> {
        let number = |p: &mut Self| {
            (p.toks("listen to") && p.second_person_possessive() && p.tok("heart")).then_some(Sentence::InputNumber)
        };
        let char = |p: &mut Self| {
            (p.tok("open") && p.second_person_possessive() && p.tok("mind")).then_some(Sentence::InputChar)
        };
        let s = self.attempt(number).or_else(|| self.attempt(char))?;
        self.end_mark().map(|()| s)
    }

    fn push(&mut self) -> Option<Sentence> {
        self.tok("Remember").then_some(())?;
        let value = self.value()?;
        self.end_mark().map(|()| Sentence::Push(value))
    }

    fn pop(&mut self) -> Option<Sentence> {
        self.tok("Recall").then_some(())?;
        self.text_before_punctuation();
        self.end_mark().map(|()| Sentence::Pop)
    }

    /// `expression | first person | second person | noun phrase | character name | nothing`.
    fn value(&mut self) -> Option<Value> {
        self.attempt(Reader::binary)
            .or_else(|| self.attempt(Reader::unary))
            .or_else(|| self.one_of(&["I", "me", "myself"]).map(|_| Value::Me))
            .or_else(|| {
                self.one_of(&["thee", "thou", "you", "thyself", "yourself"])
                    .map(|_| Value::You)
            })
            .or_else(|| self.attempt(|p| p.noun_phrase(true)))
            .or_else(|| self.attempt(|p| p.noun_phrase(false)))
            .or_else(|| self.character().map(Value::Character))
            .or_else(|| self.one_of(&["nothing", "zero"]).map(|_| Value::Nothing))
    }

    fn binary(&mut self) -> Option<Value> {
        let ops = [
            "the difference between",
            "the product of",
            "the quotient between",
            "the remainder of the quotient between",
            "the sum of",
        ];
        let op = [
            Binary::Difference,
            Binary::Product,
            Binary::Quotient,
            Binary::Remainder,
            Binary::Sum,
        ];
        let op = op[self.one_of(&ops)?];
        let first = self.value()?;
        self.tok("and").then_some(())?;
        let second = self.value()?;
        Some(Value::Binary(op, Box::new(first), Box::new(second)))
    }

    fn unary(&mut self) -> Option<Value> {
        let ops = [
            "the cube of",
            "the factorial of",
            "the square of",
            "the square root of",
            "twice",
        ];
        let op = [
            Unary::Cube,
            Unary::Factorial,
            Unary::Square,
            Unary::SquareRoot,
            Unary::Twice,
        ];
        let op = op[self.one_of(&ops)?];
        Some(Value::Unary(op, Box::new(self.value()?)))
    }

    /// `[article | possessive] adjective* noun`, negative or positive.
    fn noun_phrase(&mut self, negative: bool) -> Option<Value> {
        let determiners = [
            "a", "an", "the", "mine", "my", "thine", "thy", "your", "his", "her", "its", "their",
        ];
        self.one_of(&determiners);
        let mut adjectives: u32 = 0;
        loop {
            let found = if negative {
                self.one_of(NEGATIVE_ADJECTIVES).is_some() || self.one_of(NEUTRAL_ADJECTIVES).is_some()
            } else {
                self.one_of(POSITIVE_ADJECTIVES).is_some() || self.one_of(NEUTRAL_ADJECTIVES).is_some()
            };
            if !found {
                break;
            }
            adjectives = adjectives.saturating_add(1);
        }
        let noun = if negative {
            self.one_of(NEGATIVE_NOUNS).is_some()
        } else {
            self.one_of(POSITIVE_NOUNS).is_some() || self.one_of(NEUTRAL_NOUNS).is_some()
        };
        noun.then_some(Value::Noun { negative, adjectives })
    }
}
