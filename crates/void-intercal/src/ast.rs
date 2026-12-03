//! A parsed program: statements, their bodies and expressions.

use crate::lex::Gerund;

/// The four kinds of variable: `.` 16-bit, `:` 32-bit, `,` array of 16-bit, `;` array of 32-bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Spot,
    TwoSpot,
    Tail,
    Hybrid,
}

impl Kind {
    /// Whether it holds 32 bits (two-spot, hybrid) rather than 16.
    pub(crate) fn wide(self) -> bool {
        matches!(self, Self::TwoSpot | Self::Hybrid)
    }

    pub(crate) fn is_array(self) -> bool {
        matches!(self, Self::Tail | Self::Hybrid)
    }
}

/// A variable: its kind and number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Var {
    pub(crate) kind: Kind,
    pub(crate) n: u64,
}

/// The unary logical operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Logic {
    And,
    Or,
    Xor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    Const(u32),
    Scalar(Var),
    /// An array element: the array and one subscript per dimension.
    Elem(Var, Vec<Expr>),
    Mingle(Box<Expr>, Box<Expr>),
    Select(Box<Expr>, Box<Expr>),
    Unary(Logic, Box<Expr>),
}

impl Expr {
    /// The width C-INTERCAL gives the expression (`typecast` in `feh2.c`): 32 for two-spots, hybrids and mingles,
    /// a select's or unary's that of its right operand, 16 otherwise.
    pub(crate) fn wide(&self) -> bool {
        match self {
            Self::Const(_) => false,
            Self::Scalar(v) | Self::Elem(v, _) => v.kind.wide(),
            Self::Mingle(..) => true,
            Self::Select(_, r) | Self::Unary(_, r) => r.wide(),
        }
    }
}

/// What `READ OUT` prints or `WRITE IN` reads: a constant (out only), a scalar, an element or a whole array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Const(u32),
    Scalar(Var),
    Elem(Var, Vec<Expr>),
    Array(Var),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Body {
    /// `.1 <- expr`, or an element.
    Assign(Item, Expr),
    /// `,1 <- #2 BY #3`.
    Dimension(Var, Vec<Expr>),
    Next(u64),
    Forget(Expr),
    Resume(Expr),
    Stash(Vec<Var>),
    Retrieve(Vec<Var>),
    Ignore(Vec<Var>),
    Remember(Vec<Var>),
    AbstainLabel(u64),
    AbstainGerunds(Vec<Gerund>),
    ReinstateLabel(u64),
    ReinstateGerunds(Vec<Gerund>),
    WriteIn(Vec<Item>),
    ReadOut(Vec<Item>),
    GiveUp,
    ComeFrom(u64),
    /// Text that is no statement: running it is C-INTERCAL's error E000 (this is how comments are written).
    Splat,
    /// A statement of C-INTERCAL's extensions this interpreter does not run (computed `ABSTAIN`, an extension's
    /// gerund).
    Unsupported,
}

impl Body {
    /// The gerund `ABSTAIN FROM` and `REINSTATE` name this statement by (`CALCULATING` covers dimensioning).
    pub(crate) fn gerund(&self) -> Option<Gerund> {
        Some(match self {
            Self::Assign(..) | Self::Dimension(..) => Gerund::Calculating,
            Self::Next(_) => Gerund::Nexting,
            Self::Forget(_) => Gerund::Forgetting,
            Self::Resume(_) => Gerund::Resuming,
            Self::Stash(_) => Gerund::Stashing,
            Self::Retrieve(_) => Gerund::Retrieving,
            Self::Ignore(_) => Gerund::Ignoring,
            Self::Remember(_) => Gerund::Remembering,
            Self::AbstainLabel(_) | Self::AbstainGerunds(_) => Gerund::Abstaining,
            Self::ReinstateLabel(_) | Self::ReinstateGerunds(_) => Gerund::Reinstating,
            Self::WriteIn(_) => Gerund::WritingIn,
            Self::ReadOut(_) => Gerund::ReadingOut,
            Self::ComeFrom(_) => Gerund::ComingFrom,
            Self::GiveUp | Self::Splat | Self::Unsupported => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Statement {
    pub(crate) label: Option<u64>,
    /// `NOT` or `N'T`: the statement starts abstained.
    pub(crate) not: bool,
    pub(crate) body: Body,
    /// The byte offset of the statement's first token, for errors.
    pub(crate) at: usize,
}
