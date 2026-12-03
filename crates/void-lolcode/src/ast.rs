//! The program as lci 0.11.2's parser builds it. Every statement and expression keeps the offset of its first token.

/// A type name after `ITZ A`, `MAEK … A` or `IS NOW A` (NUMBAR and BUKKIT are refused when parsed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Noob,
    Troof,
    Numbr,
    Yarn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arith {
    Sum,
    Diff,
    Produkt,
    Quoshunt,
    Mod,
    Biggr,
    Smallr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logic {
    Both,
    Either,
    Won,
}

/// A literal: what an `OMG` case compares with, and a constant expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Literal<'s> {
    Troof(bool),
    Numbr(i64),
    Yarn(&'s [u8]),
}

#[derive(Clone, Debug)]
pub struct Expr<'s> {
    pub at: usize,
    pub kind: ExprKind<'s>,
}

#[derive(Clone, Debug)]
pub enum ExprKind<'s> {
    Literal(Literal<'s>),
    Var(&'s [u8]),
    Cast(Box<Expr<'s>>, Type),
    Call(&'s [u8], Vec<Expr<'s>>),
    Arith(Arith, Box<[Expr<'s>; 2]>),
    /// `BOTH OF` and friends take two operands, `ALL OF` and `ANY OF` any number.
    Logic(Logic, Vec<Expr<'s>>),
    Not(Box<Expr<'s>>),
    Same(bool, Box<[Expr<'s>; 2]>),
    Smoosh(Vec<Expr<'s>>),
}

#[derive(Clone, Debug)]
pub struct Stmt<'s> {
    pub at: usize,
    pub kind: StmtKind<'s>,
}

#[derive(Clone, Debug)]
pub enum StmtKind<'s> {
    Expr(Expr<'s>),
    Visible(Vec<Expr<'s>>, bool),
    Gimmeh(&'s [u8]),
    Declare(&'s [u8], Init<'s>),
    Assign(&'s [u8], Expr<'s>),
    /// `R NOOB`: the variable keeps its name and holds NOOB.
    Deallocate(&'s [u8]),
    Recast(&'s [u8], Type),
    If {
        yes: Vec<Stmt<'s>>,
        mebbe: Vec<(Expr<'s>, Vec<Stmt<'s>>)>,
        no: Option<Vec<Stmt<'s>>>,
    },
    Switch {
        cases: Vec<(Literal<'s>, Vec<Stmt<'s>>)>,
        default: Option<Vec<Stmt<'s>>>,
    },
    Gtfo,
    Found(Expr<'s>),
    Loop(Box<Loop<'s>>),
    /// A function definition: an index into [`Program::funcs`].
    Define(&'s [u8], usize),
}

/// What `I HAS A` starts a variable with.
#[derive(Clone, Debug)]
pub enum Init<'s> {
    Noob,
    Expr(Expr<'s>),
    Type(Type),
}

#[derive(Clone, Debug)]
pub struct Loop<'s> {
    /// The loop variable, local to the loop and starting at 0, with how each turn updates it.
    pub var: Option<(&'s [u8], Update<'s>)>,
    /// Checked before each turn; `TIL` is kept as its negation, as lci does.
    pub guard: Option<Expr<'s>>,
    pub body: Vec<Stmt<'s>>,
}

#[derive(Clone, Debug)]
pub enum Update<'s> {
    /// `UPPIN` (+1) or `NERFIN` (-1).
    Step(i64),
    /// `I IZ f YR var MKAY`: the variable becomes what the function returns.
    Call(Expr<'s>),
}

#[derive(Clone, Debug)]
pub struct Func<'s> {
    pub params: Vec<&'s [u8]>,
    pub body: Vec<Stmt<'s>>,
}

#[derive(Clone, Debug)]
pub struct Program<'s> {
    pub main: Vec<Stmt<'s>>,
    pub funcs: Vec<Func<'s>>,
}
