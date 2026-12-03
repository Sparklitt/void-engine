//! Tokens to statements, type-checked as the compiler checks them: a program that would not compile is refused
//! before anything runs, whether or not the faulty statement would be reached.

use std::collections::BTreeMap;

use void_stage::RunError;

use crate::lex::{Part, Tok, error};

/// The types of this subset: 🔡 strings, 🔢 integers, 👌 booleans, 🍨 lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Type {
    Str,
    Int,
    Bool,
    List(Box<Type>),
}

#[derive(Clone, Debug)]
pub(crate) enum Expr {
    Str(Vec<Part>),
    Int(i64),
    Bool(bool),
    List(Vec<Expr>),
    Var(String),
}

#[derive(Clone, Debug)]
pub(crate) enum Stmt {
    /// 😀 a string❗: prints it and a line feed.
    Print(Expr),
    /// `value ➡ name`, `value ➡ 🖍🆕 name` and `value ➡ 🖍 name`: binds or rebinds in the innermost scope that has it.
    Bind(Expr, String),
    /// 🔂 name list 🍇 ... 🍉
    ForIn(String, Expr, Vec<Stmt>),
    /// 🔁 condition 🍇 ... 🍉
    While(Expr, Vec<Stmt>),
}

/// A name in scope: its type and whether 🖍 may rebind it.
struct Binding {
    ty: Type,
    mutable: bool,
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    pos: usize,
    scopes: Vec<BTreeMap<String, Binding>>,
    /// Where the source ends, for errors there.
    end: usize,
}

/// The statements of the 🏁 block, the program's only top-level item in this subset.
pub(crate) fn program(toks: Vec<(Tok, usize)>, end: usize) -> Result<Vec<Stmt>, RunError> {
    let mut p = Parser {
        toks,
        pos: 0,
        scopes: Vec::new(),
        end,
    };
    let at = p.at();
    if p.next() != Some(Tok::Flag) {
        return Err(error("no-start", at));
    }
    let body = p.block(BTreeMap::new())?;
    match p.toks.get(p.pos) {
        None => Ok(body),
        Some(&(_, at)) => Err(error("unsupported", at)),
    }
}

impl Parser {
    fn at(&self) -> usize {
        self.toks.get(self.pos).map_or(self.end, |&(_, at)| at)
    }

    fn next(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.pos).map(|(t, _)| t.clone());
        self.pos += 1;
        tok
    }

    fn expect(&mut self, tok: &Tok, kind: &'static str) -> Result<(), RunError> {
        let at = self.at();
        if self.next().as_ref() == Some(tok) {
            Ok(())
        } else {
            Err(error(kind, at))
        }
    }

    /// 🍇 statements 🍉, in a new scope that starts with `scope` (a loop's variable).
    fn block(&mut self, scope: BTreeMap<String, Binding>) -> Result<Vec<Stmt>, RunError> {
        self.expect(&Tok::Open, "expected-block")?;
        self.scopes.push(scope);
        let mut body = Vec::new();
        while self.toks.get(self.pos).map(|(t, _)| t) != Some(&Tok::Close) {
            if self.pos >= self.toks.len() {
                return Err(error("unclosed-block", self.end));
            }
            body.push(self.statement()?);
        }
        self.pos += 1;
        self.scopes.pop();
        Ok(body)
    }

    fn statement(&mut self) -> Result<Stmt, RunError> {
        let at = self.at();
        match self.toks.get(self.pos).map(|(t, _)| t) {
            Some(Tok::Grin) => {
                self.pos += 1;
                let (expr, ty) = self.expr()?;
                if ty != Type::Str {
                    return Err(error("type", at));
                }
                self.expect(&Tok::Bang, "expected-bang")?;
                Ok(Stmt::Print(expr))
            }
            Some(Tok::ForIn) => {
                self.pos += 1;
                let name = self.name()?;
                let (list, ty) = self.expr()?;
                let Type::List(item) = ty else {
                    return Err(error("type", at));
                };
                if self.lookup(&name).is_some() {
                    return Err(error("redeclared", at));
                }
                let binding = Binding {
                    ty: *item,
                    mutable: false,
                };
                let body = self.block(BTreeMap::from([(name.clone(), binding)]))?;
                Ok(Stmt::ForIn(name, list, body))
            }
            Some(Tok::While) => {
                self.pos += 1;
                let (cond, ty) = self.expr()?;
                if ty != Type::Bool {
                    return Err(error("type", at));
                }
                Ok(Stmt::While(cond, self.block(BTreeMap::new())?))
            }
            _ => self.bind(at),
        }
    }

    /// `value ➡ [🖍[🆕]] name`.
    fn bind(&mut self, at: usize) -> Result<Stmt, RunError> {
        let (value, ty) = self.expr()?;
        self.expect(&Tok::Arrow, "unsupported")?;
        let crayon = self.toks.get(self.pos).map(|(t, _)| t) == Some(&Tok::Crayon);
        if crayon {
            self.pos += 1;
        }
        let new = crayon && self.toks.get(self.pos).map(|(t, _)| t) == Some(&Tok::New);
        if new {
            self.pos += 1;
        }
        let name = self.name()?;
        if crayon && !new {
            let b = self.lookup(&name).ok_or(error("undeclared", at))?;
            if !b.mutable {
                return Err(error("frozen", at));
            }
            if b.ty != ty {
                return Err(error("type", at));
            }
        } else {
            self.declare(&name, ty, new, at)?;
        }
        Ok(Stmt::Bind(value, name))
    }

    fn name(&mut self) -> Result<String, RunError> {
        let at = self.at();
        match self.next() {
            Some(Tok::Ident(n)) => Ok(n),
            _ => Err(error("expected-name", at)),
        }
    }

    fn lookup(&self, name: &str) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    /// A new name in the innermost scope; one already visible is refused (shadowing is left out of this subset).
    fn declare(&mut self, name: &str, ty: Type, mutable: bool, at: usize) -> Result<(), RunError> {
        if self.lookup(name).is_some() {
            return Err(error("redeclared", at));
        }
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_owned(), Binding { ty, mutable });
        }
        Ok(())
    }

    fn expr(&mut self) -> Result<(Expr, Type), RunError> {
        let at = self.at();
        match self.next() {
            Some(Tok::Str(parts)) => {
                for part in &parts {
                    if let Part::Var(name, at) = part {
                        let b = self.lookup(name).ok_or(error("undeclared", *at))?;
                        if !matches!(b.ty, Type::Str | Type::Int) {
                            return Err(error("type", *at));
                        }
                    }
                }
                Ok((Expr::Str(parts), Type::Str))
            }
            Some(Tok::Int(n)) => Ok((Expr::Int(n), Type::Int)),
            Some(Tok::Bool(b)) => Ok((Expr::Bool(b), Type::Bool)),
            Some(Tok::Ident(name)) => {
                let ty = self.lookup(&name).ok_or(error("undeclared", at))?.ty.clone();
                Ok((Expr::Var(name), ty))
            }
            Some(Tok::Popcorn) => {
                let mut items = Vec::new();
                let mut item_ty = None;
                while self.toks.get(self.pos).map(|(t, _)| t) != Some(&Tok::Eggplant) {
                    let at = self.at();
                    let (e, ty) = self.expr()?;
                    if item_ty.get_or_insert_with(|| ty.clone()) != &ty {
                        return Err(error("type", at));
                    }
                    items.push(e);
                }
                self.pos += 1;
                let ty = item_ty.ok_or(error("empty-list", at))?;
                Ok((Expr::List(items), Type::List(Box::new(ty))))
            }
            _ => Err(error("unsupported", at)),
        }
    }
}
