//! What a play is once read: its cast, acts, scenes and events, and the values its sentences compute.

/// A value: whom it names, or how it is computed. Characters are indices into `words::CHARACTERS`.
#[derive(Debug, Clone)]
pub enum Value {
    Me,
    You,
    Character(usize),
    /// A noun phrase: ±2 to the number of adjectives, checked for overflow when it is evaluated.
    Noun {
        negative: bool,
        adjectives: u32,
    },
    Nothing,
    Unary(Unary, Box<Value>),
    Binary(Binary, Box<Value>, Box<Value>),
}

#[derive(Debug, Clone, Copy)]
pub enum Unary {
    Cube,
    Factorial,
    Square,
    SquareRoot,
    Twice,
}

#[derive(Debug, Clone, Copy)]
pub enum Binary {
    Difference,
    Product,
    Quotient,
    Remainder,
    Sum,
}

/// A question's comparison of its first value with its second.
#[derive(Debug, Clone, Copy)]
pub enum Comparison {
    Greater,
    Less,
    Equal,
}

#[derive(Debug, Clone)]
pub enum Sentence {
    Question(Value, Comparison, Value),
    Assign(Value),
    /// The scene's numeral as written: the reference compares the text, not the number.
    Goto(String),
    OutputNumber,
    OutputChar,
    InputNumber,
    InputChar,
    Push(Value),
    Pop,
}

#[derive(Debug, Clone)]
pub enum Event {
    Enter(Vec<usize>),
    Exit(usize),
    Exeunt(Option<Vec<usize>>),
    Pause,
    /// One sentence of a line: its speaker, `If so` (true) or `If not` (false), and what it does.
    Line {
        speaker: usize,
        condition: Option<bool>,
        sentence: Sentence,
    },
}

pub struct Scene {
    pub numeral: String,
    pub at: usize,
    pub events: Vec<(usize, Event)>,
}

pub struct Act {
    pub numeral: String,
    pub at: usize,
    pub scenes: Vec<Scene>,
}

pub struct Play {
    /// The dramatis personae, with where each is declared.
    pub personae: Vec<(usize, usize)>,
    pub acts: Vec<Act>,
}
