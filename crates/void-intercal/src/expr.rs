//! Expressions as C-INTERCAL's grammar (`parser.y`) reads them: no precedence, select and mingle associate to the
//! right, sparks and rabbit-ears group, a unary operator sits after a variable's mark or just inside a group. A quote
//! where an operand is due opens a group, anywhere else it closes one.

use crate::ast::{Expr, Item, Kind, Logic, Var};
use crate::constants::expr::CONSTANT_MAX;
use crate::lex::{Tok, Unary};

/// A cursor over one statement's tokens. `None` from a method means the tokens are no such thing.
pub(crate) struct Cursor<'a> {
    pub(crate) toks: &'a [Tok],
    pub(crate) i: usize,
    /// A constant over [`CONSTANT_MAX`] was read: the program is refused if the statement parses.
    pub(crate) too_big: bool,
}

impl Cursor<'_> {
    pub(crate) fn peek(&self) -> Option<Tok> {
        self.toks.get(self.i).copied()
    }

    pub(crate) fn peek_at(&self, ahead: usize) -> Option<Tok> {
        self.toks.get(self.i + ahead).copied()
    }

    pub(crate) fn eat(&mut self, tok: Tok) -> Option<()> {
        (self.peek()? == tok).then(|| self.i += 1)
    }

    pub(crate) fn done(&self) -> bool {
        self.i == self.toks.len()
    }

    fn number(&mut self) -> Option<u64> {
        let Tok::Number(n) = self.peek()? else {
            return None;
        };
        self.i += 1;
        Some(n)
    }

    /// A variable of the given kinds: its mark, then its number.
    pub(crate) fn var(&mut self, arrays: bool, scalars: bool) -> Option<Var> {
        let kind = match self.peek()? {
            Tok::Spot if scalars => Kind::Spot,
            Tok::TwoSpot if scalars => Kind::TwoSpot,
            Tok::Tail if arrays => Kind::Tail,
            Tok::Hybrid if arrays => Kind::Hybrid,
            _ => return None,
        };
        let Some(Tok::Number(n)) = self.peek_at(1) else {
            return None;
        };
        self.i += 2;
        Some(Var { kind, n })
    }

    fn constant(&mut self, n: u64) -> Expr {
        self.too_big |= n > CONSTANT_MAX;
        Expr::Const(u32::try_from(n.min(CONSTANT_MAX)).unwrap_or_default())
    }

    /// `expr`: an operand, then optionally `~` or `$` and an expression; or a subscripted element alone.
    pub(crate) fn expr(&mut self) -> Option<Expr> {
        if matches!(self.peek()?, Tok::Tail | Tok::Hybrid) {
            let (array, subs) = self.element()?;
            return Some(Expr::Elem(array, subs));
        }
        let left = self.unambig()?;
        match self.peek() {
            Some(Tok::Select) => {
                self.i += 1;
                Some(Expr::Select(Box::new(left), Box::new(self.expr()?)))
            }
            Some(Tok::Mingle) => {
                self.i += 1;
                Some(Expr::Mingle(Box::new(left), Box::new(self.expr()?)))
            }
            _ => Some(left),
        }
    }

    /// `,1 SUB` and one or more subscripts; after the first, a quote ends the list (yacc's precedence there), and
    /// a nested element may only come last.
    pub(crate) fn element(&mut self) -> Option<(Var, Vec<Expr>)> {
        let array = self.var(true, false)?;
        self.eat(Tok::Sub)?;
        let mut subs = Vec::new();
        loop {
            match self.peek() {
                Some(Tok::Tail | Tok::Hybrid) => {
                    let (inner, inner_subs) = self.element()?;
                    subs.push(Expr::Elem(inner, inner_subs));
                    break;
                }
                Some(Tok::Spark | Tok::Ears) if !subs.is_empty() => break,
                Some(Tok::Mesh | Tok::Spot | Tok::TwoSpot | Tok::Spark | Tok::Ears | Tok::Unary(_)) => {
                    subs.push(self.unambig()?);
                }
                _ => break,
            }
        }
        (!subs.is_empty()).then_some((array, subs))
    }

    /// An operand: prefix unary operators, then a constant, a scalar or a group.
    fn unambig(&mut self) -> Option<Expr> {
        if let Some(Tok::Unary(u)) = self.peek() {
            self.i += 1;
            return Some(Expr::Unary(logic(u)?, Box::new(self.unambig()?)));
        }
        match self.peek()? {
            Tok::Mesh | Tok::Spot | Tok::TwoSpot => self.marked(),
            quote @ (Tok::Spark | Tok::Ears) => {
                self.i += 1;
                let inner = if let Some(Tok::Unary(u)) = self.peek() {
                    self.i += 1;
                    Expr::Unary(logic(u)?, Box::new(self.expr()?))
                } else {
                    self.expr()?
                };
                self.eat(quote)?;
                Some(inner)
            }
            _ => None,
        }
    }

    /// `#5`, `.1`, `:1`, or one with a unary operator after its mark (`.&1`).
    fn marked(&mut self) -> Option<Expr> {
        let mark = self.peek()?;
        self.i += 1;
        let op = match self.peek()? {
            Tok::Unary(u) => {
                self.i += 1;
                Some(logic(u)?)
            }
            _ => None,
        };
        let n = self.number()?;
        let operand = match mark {
            Tok::Mesh => self.constant(n),
            Tok::Spot => Expr::Scalar(Var { kind: Kind::Spot, n }),
            _ => Expr::Scalar(Var { kind: Kind::TwoSpot, n }),
        };
        Some(match op {
            Some(op) => Expr::Unary(op, Box::new(operand)),
            None => operand,
        })
    }

    /// One `READ OUT` or `WRITE IN` item: a constant (if allowed), a scalar, an element or an array.
    pub(crate) fn item(&mut self, constants: bool) -> Option<Item> {
        match self.peek()? {
            Tok::Mesh if constants => {
                self.i += 1;
                let n = self.number()?;
                let Expr::Const(c) = self.constant(n) else {
                    return None;
                };
                Some(Item::Const(c))
            }
            Tok::Tail | Tok::Hybrid if self.peek_at(2) == Some(Tok::Sub) => {
                let (array, subs) = self.element()?;
                Some(Item::Elem(array, subs))
            }
            Tok::Tail | Tok::Hybrid => Some(Item::Array(self.var(true, false)?)),
            _ => Some(Item::Scalar(self.var(false, true)?)),
        }
    }
}

/// The operators this interpreter runs; C-INTERCAL's others (`@`, `^`, `|`) make the statement unparsed here.
fn logic(u: Unary) -> Option<Logic> {
    match u {
        Unary::And => Some(Logic::And),
        Unary::Or => Some(Logic::Or),
        Unary::Xor => Some(Logic::Xor),
        Unary::Other => None,
    }
}
