//! The statements of a program, as the parser builds them and the machine runs them.

/// A value a statement reads.
#[derive(Clone, Debug)]
pub enum Operand {
    Num(i64),
    Str(String),
    Bool(bool),
    Name(String),
    /// `其`: the last value left by the statement before.
    Its,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arith {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    Eq,
    Ne,
    Gt,
    Lt,
    Le,
    Ge,
}

/// The test of a `若`.
#[derive(Clone, Debug)]
pub enum Cond {
    Truthy(Operand),
    Falsy(Operand),
    Compare(Operand, Cmp, Operand),
}

/// A function `吾有一術` defines.
#[derive(Debug)]
pub struct Func {
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

/// A statement and the byte offset of its first word.
#[derive(Debug)]
pub struct Stmt {
    pub at: usize,
    pub kind: Kind,
}

/// What a statement does.
#[derive(Debug)]
pub enum Kind {
    /// `吾有N數。曰…`: leaves `values`, then defaults up to `count`.
    Declare {
        count: usize,
        ty: &'static str,
        values: Vec<Operand>,
    },
    /// `名之曰「a」。曰「b」`: names the last values left.
    Name(Vec<String>),
    Print,
    Discard,
    Assign {
        name: String,
        index: Option<Operand>,
        value: Operand,
    },
    Arith {
        op: Arith,
        a: Operand,
        b: Operand,
    },
    Or(Operand, Operand),
    And(Operand, Operand),
    Not(Operand),
    Push(Operand),
    Length(Operand),
    Index(Operand, Operand),
    If {
        arms: Vec<(Cond, Vec<Stmt>)>,
        otherwise: Vec<Stmt>,
    },
    Repeat(Operand, Vec<Stmt>),
    Forever(Vec<Stmt>),
    ForEach {
        list: Operand,
        item: String,
        body: Vec<Stmt>,
    },
    Break,
    Continue,
    Define {
        name: String,
        func: Func,
    },
    Call {
        name: String,
        args: Vec<Operand>,
    },
    Return(Option<Operand>),
    Append {
        list: String,
        values: Vec<Operand>,
    },
    Concat(Operand, Vec<Operand>),
}
