//! A parsed program. Names carry their byte offset and, once `check` has run, the slot or method they name.

/// The methods in source order; the main method has no name.
#[derive(Debug)]
pub struct Program {
    pub methods: Vec<Method>,
}

#[derive(Debug)]
pub struct Method {
    pub name: Option<Name>,
    pub at: usize,
    pub params: Vec<Name>,
    pub returns: bool,
    pub body: Vec<Statement>,
    /// Its variables, parameters first: filled by `check`.
    pub slots: usize,
}

#[derive(Debug)]
pub struct Name {
    pub text: Vec<u8>,
    pub at: usize,
    /// The variable's slot or the method's index: filled by `check`.
    pub index: usize,
}

/// A number, a variable, or a boolean (the jar compiles `@NO PROBLEMO` to 1 and `@I LIED` to 0).
#[derive(Debug)]
pub enum Operand {
    Number(i32),
    Var(Name),
}

#[derive(Debug)]
pub struct Statement {
    pub at: usize,
    pub kind: Kind,
}

#[derive(Debug)]
pub enum Kind {
    Declare {
        var: Name,
        init: Operand,
    },
    PrintInt(Operand),
    PrintText(Vec<u8>),
    Assign {
        var: Name,
        first: Operand,
        ops: Vec<(Op, Operand)>,
    },
    If {
        cond: Operand,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
    While {
        cond: Operand,
        body: Vec<Statement>,
    },
    Call {
        target: Option<Name>,
        method: Name,
        args: Vec<Operand>,
    },
    Read {
        target: Option<Name>,
    },
    Return(Option<Operand>),
}

/// An operation of an assignment, applied left to right to the value so far.
#[derive(Clone, Copy, Debug)]
pub enum Op {
    Plus,
    Minus,
    Times,
    Divide,
    Modulo,
    Or,
    And,
    Equal,
    Greater,
}

impl Op {
    /// The comparisons and logic, which the jar compiles with a stack map frame.
    pub fn frames(self) -> bool {
        matches!(self, Self::Or | Self::And | Self::Equal | Self::Greater)
    }
}
