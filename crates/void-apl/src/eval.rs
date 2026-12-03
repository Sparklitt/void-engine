//! Reads a statement right to left, as APL does: the rightmost array, then each function to its left, dyadic when
//! an array stands left of it. Names are looked up when the reading reaches them, so `R∘.×R←⍳9` sees the `R` it
//! has just assigned. A top-level statement that assigns nothing prints its value, as GNU APL's script mode does.

use crate::constants::eval::{DEFAULT_PW, DEPTH};
use std::collections::BTreeMap;
use std::rc::Rc;

use void_stage::{Meter, RunError};

use crate::array::{self, Array, Scalar};
use crate::fault;
use crate::lex::{Tok, Token};
use crate::units::{Unit, statements, units};

/// A function: a primitive, a dfn, `⎕UCS`, or one an operator derives.
#[derive(Clone, Debug)]
pub enum Fun {
    Prim(char),
    Dfn(Rc<Vec<Token>>),
    Ucs,
    Reduce(Box<Fun>),
    Scan(Box<Fun>),
    Each(Box<Fun>),
    Outer(Box<Fun>),
    Inner(Box<Fun>, Box<Fun>),
}

#[derive(Clone, Debug)]
pub enum Item {
    Array(Array),
    Fun(Fun),
}

/// One dfn call: its arguments, itself (`∇`) and its local names.
struct Frame {
    alpha: Option<Array>,
    omega: Array,
    del: Rc<Vec<Token>>,
    names: BTreeMap<String, Item>,
}

pub struct Machine {
    pub meter: Meter,
    globals: BTreeMap<String, Item>,
    frames: Vec<Frame>,
    pw: i64,
    depth: usize,
}

impl Machine {
    pub fn new(meter: Meter) -> Self {
        Self {
            meter,
            globals: BTreeMap::new(),
            frames: Vec::new(),
            pw: DEFAULT_PW,
            depth: 0,
        }
    }

    pub fn program(&mut self, toks: &[Token]) -> Result<(), RunError> {
        for st in statements(toks) {
            let us = units(st)?;
            let at = us.first().map_or(0, Unit::at);
            let item = self.expr(&us).map_err(|e| locate(e, at))?;
            if let (false, Item::Array(a)) = (assigns(&us), item) {
                self.print(&a).map_err(|e| locate(e, at))?;
            }
        }
        Ok(())
    }

    fn print(&mut self, a: &Array) -> Result<(), RunError> {
        for line in array::display(a)? {
            if i64::try_from(line.chars().count()).unwrap_or(i64::MAX) > self.pw {
                return Err(fault("print-width"));
            }
            self.meter.emit(line.as_bytes())?;
            self.meter.emit(b"\n")?;
        }
        Ok(())
    }

    /// The value of a statement or group.
    pub fn expr(&mut self, us: &[Unit]) -> Result<Item, RunError> {
        self.depth += 1;
        if self.depth > DEPTH {
            return Err(fault("depth"));
        }
        let out = self.read(us);
        self.depth -= 1;
        out
    }

    fn read(&mut self, us: &[Unit]) -> Result<Item, RunError> {
        let mut memo = vec![None; us.len()];
        let mut i = us.len();
        let mut val = if i > 0 && self.is_array(us, i - 1, &mut memo)? {
            let (a, s) = self.array(us, i, &mut memo)?;
            i = s;
            Item::Array(a)
        } else {
            let (f, s) = self.function(us, i, &mut memo)?;
            i = s;
            Item::Fun(f)
        };
        while i > 0 {
            if us[i - 1].tok() == Some(&Tok::Assign) {
                self.assign(us.get(i.wrapping_sub(2)), &val)?;
                i -= 2;
                continue;
            }
            let Item::Array(w) = val else {
                return Err(fault("syntax"));
            };
            let (f, s) = self.function(us, i, &mut memo)?;
            val = if s > 0 && us[s - 1].tok() != Some(&Tok::Assign) && self.is_array(us, s - 1, &mut memo)? {
                let (a, s2) = self.array(us, s, &mut memo)?;
                i = s2;
                Item::Array(self.apply(&f, Some(a), w)?)
            } else {
                i = s;
                Item::Array(self.apply(&f, None, w)?)
            };
        }
        Ok(val)
    }

    fn assign(&mut self, target: Option<&Unit>, val: &Item) -> Result<(), RunError> {
        match (target.and_then(Unit::tok), val) {
            (Some(Tok::Name(n)), v) => {
                let names = match self.frames.last_mut() {
                    Some(f) => &mut f.names,
                    None => &mut self.globals,
                };
                names.insert(n.clone(), v.clone());
                Ok(())
            }
            (Some(Tok::Quad(q)), Item::Array(a)) if q.is_empty() => self.print(a),
            (Some(Tok::Quad(q)), Item::Array(a)) if q == "PW" => {
                self.pw = a.one_num()?;
                Ok(())
            }
            _ => Err(fault("syntax")),
        }
    }

    fn lookup(&self, name: &str) -> Result<Item, RunError> {
        self.frames
            .last()
            .and_then(|f| f.names.get(name))
            .or_else(|| self.globals.get(name))
            .cloned()
            .ok_or(fault("value-error"))
    }

    /// The unit at `i` as an item, or `None` when it is no value (a glyph, an arrow); groups are read once.
    fn item(&mut self, us: &[Unit], i: usize, memo: &mut [Option<Item>]) -> Result<Option<Item>, RunError> {
        if let Some(m) = &memo[i] {
            return Ok(Some(m.clone()));
        }
        let it = match &us[i] {
            Unit::Group(toks, _) => Some(self.expr(&units(toks)?)?),
            Unit::Dfn(body, _) => Some(Item::Fun(Fun::Dfn(body.clone()))),
            Unit::Index(..) => None,
            Unit::Tok(t) => match &t.tok {
                Tok::Num(n) => Some(Item::Array(Array::num(*n))),
                Tok::Str(s) if s.chars().count() == 1 => Some(Item::Array(Array::scalar(Scalar::Char(
                    s.chars().next().unwrap_or(' '),
                )))),
                Tok::Str(s) => Some(Item::Array(Array::chars(s))),
                Tok::Name(n) if us.get(i + 1).and_then(Unit::tok) == Some(&Tok::Assign) => None,
                Tok::Name(n) => Some(self.lookup(n)?),
                Tok::Alpha => Some(Item::Array(self.frame()?.alpha.clone().ok_or(fault("value-error"))?)),
                Tok::Omega => Some(Item::Array(self.frame()?.omega.clone())),
                Tok::Del => Some(Item::Fun(Fun::Dfn(self.frame()?.del.clone()))),
                Tok::Quad(q) if q == "PW" => Some(Item::Array(Array::num(self.pw))),
                Tok::Quad(q) if q == "UCS" => Some(Item::Fun(Fun::Ucs)),
                Tok::Prim(c) => Some(Item::Fun(Fun::Prim(*c))),
                _ => None,
            },
        };
        memo[i].clone_from(&it);
        Ok(it)
    }

    fn frame(&self) -> Result<&Frame, RunError> {
        self.frames.last().ok_or(fault("value-error"))
    }

    fn is_array(&mut self, us: &[Unit], i: usize, memo: &mut [Option<Item>]) -> Result<bool, RunError> {
        if matches!(us[i], Unit::Index(..)) {
            return Ok(i > 0 && self.is_array(us, i - 1, memo)?);
        }
        Ok(matches!(self.item(us, i, memo)?, Some(Item::Array(_))))
    }

    /// The array (a strand of atoms, each perhaps indexed) ending before `end`, and where it starts.
    fn array(&mut self, us: &[Unit], end: usize, memo: &mut [Option<Item>]) -> Result<(Array, usize), RunError> {
        let mut atoms = Vec::new();
        let mut i = end;
        while i > 0 && self.is_array(us, i - 1, memo)? {
            let mut index = None;
            if let Unit::Index(axes, _) = &us[i - 1] {
                index = Some(axes.clone());
                i -= 1;
            }
            let Some(Item::Array(mut a)) = self.item(us, i - 1, memo)? else {
                return Err(fault("syntax"));
            };
            if let Some(axes) = index {
                a = self.index(&a, &axes)?;
            }
            atoms.push(a);
            i -= 1;
        }
        atoms.reverse();
        let a = match atoms.len() {
            0 => return Err(fault("syntax")),
            1 => atoms.remove(0),
            _ => Array::vector(atoms.into_iter().map(Array::into_item).collect())?,
        };
        Ok((a, i))
    }

    /// The function ending before `end`, with its operators, and where it starts.
    fn function(&mut self, us: &[Unit], end: usize, memo: &mut [Option<Item>]) -> Result<(Fun, usize), RunError> {
        if end == 0 {
            return Err(fault("syntax"));
        }
        let (f, s) = match us[end - 1].tok() {
            Some(Tok::Op(o @ ('/' | '\\' | '¨'))) => {
                if *o == '/' && end >= 2 && self.is_array(us, end - 2, memo)? {
                    (Fun::Prim('/'), end - 1)
                } else {
                    let (g, s) = self.function(us, end - 1, memo)?;
                    let g = Box::new(g);
                    (
                        match o {
                            '/' => Fun::Reduce(g),
                            '\\' => Fun::Scan(g),
                            _ => Fun::Each(g),
                        },
                        s,
                    )
                }
            }
            _ => match self.item(us, end - 1, memo)? {
                Some(Item::Fun(f)) => (f, end - 1),
                _ => return Err(fault("syntax")),
            },
        };
        if s >= 2 && us[s - 1].tok() == Some(&Tok::Op('.')) {
            if us[s - 2].tok() == Some(&Tok::Op('∘')) {
                return Ok((Fun::Outer(Box::new(f)), s - 2));
            }
            let (g, s2) = match self.item(us, s - 2, memo)? {
                Some(Item::Fun(g)) => (g, s - 2),
                _ => return Err(fault("syntax")),
            };
            return Ok((Fun::Inner(Box::new(g), Box::new(f)), s2));
        }
        Ok((f, s))
    }

    /// Runs a dfn. A last statement `∇ x` or `a ∇ x` loops instead of nesting (a tail call), so `{∇⍵}` runs to the
    /// step budget.
    pub fn dfn(&mut self, body: &Rc<Vec<Token>>, alpha: Option<Array>, omega: Array) -> Result<Array, RunError> {
        self.frames.push(Frame {
            alpha,
            omega,
            del: body.clone(),
            names: BTreeMap::new(),
        });
        let out = self.dfn_body(body);
        self.frames.pop();
        out
    }

    fn dfn_body(&mut self, body: &Rc<Vec<Token>>) -> Result<Array, RunError> {
        'call: loop {
            self.meter.step()?;
            for st in statements(body) {
                let us = units(st)?;
                let tail = match us.iter().map(Unit::tok).collect::<Vec<_>>().as_slice() {
                    [Some(Tok::Del), ..] => Some(0),
                    [_, Some(Tok::Del), ..] => Some(1),
                    _ => None,
                };
                if let Some(k) = tail {
                    let Item::Array(w) = self.expr(&us[k + 1..])? else {
                        return Err(fault("syntax"));
                    };
                    let a = if k == 1 {
                        match self.expr(&us[..1])? {
                            Item::Array(a) => Some(a),
                            // `f ∇ x` is f of a call, not a tail call.
                            Item::Fun(f) => {
                                let r = self.dfn(body, None, w)?;
                                return self.apply(&f, None, r);
                            }
                        }
                    } else {
                        None
                    };
                    let f = self.frames.last_mut().ok_or(fault("syntax"))?;
                    (f.alpha, f.omega, f.names) = (a, w, BTreeMap::new());
                    continue 'call;
                }
                let item = self.expr(&us)?;
                if !assigns(&us) {
                    return match item {
                        Item::Array(a) => Ok(a),
                        Item::Fun(_) => Err(fault("syntax")),
                    };
                }
            }
            return Err(fault("no-result"));
        }
    }
}

/// Whether a statement's leftmost arrow makes it an assignment (`x←…`, `⎕←…`).
fn assigns(us: &[Unit]) -> bool {
    us.get(1).and_then(Unit::tok) == Some(&Tok::Assign)
}

fn locate(e: RunError, at: usize) -> RunError {
    match e {
        RunError::Program { kind, at: None } => RunError::Program { kind, at: Some(at) },
        other => other,
    }
}
