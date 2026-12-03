//! What the jar refuses while compiling, and what it compiles into a class the JVM will not load, refused before a
//! run (E62). Fills each name's slot or method index.
//!
//! The jar writes its stack map frames by hand (`ConditionNode`, `WhileNode`, `ReturnNode` and the logic nodes): a
//! frame lists the variables declared so far, and the frame after a return copies the frame before it. Hence the
//! rules on where a declaration, a loop and a return may stand; each was checked against the jar.

use crate::constants::check::MAX_LOCALS;
use std::collections::BTreeMap;

use void_stage::RunError;

use crate::ast::{Kind, Method, Name, Operand, Program, Statement};
use crate::error;

/// The name the jar gives the main method in the class it writes.
const MAIN: &[u8] = b"main";

/// A method's arity and whether it returns a value.
struct Sig {
    params: usize,
    returns: bool,
}

pub fn program(program: &mut Program) -> Result<usize, RunError> {
    let mut names = BTreeMap::new();
    let mut main = None;
    for (i, m) in program.methods.iter().enumerate() {
        let (text, at) = if let Some(n) = &m.name {
            (n.text.as_slice(), n.at)
        } else {
            main = Some(i);
            (MAIN, m.at)
        };
        if names.insert(text.to_vec(), i).is_some() {
            return Err(error("duplicate-method", at));
        }
    }
    let main = main.ok_or_else(|| error("no-main", 0))?;
    let sigs: Vec<Sig> = program
        .methods
        .iter()
        .map(|m| Sig {
            params: m.params.len(),
            returns: m.returns,
        })
        .collect();
    for (i, m) in program.methods.iter_mut().enumerate() {
        let mut scope = Scope {
            names: &names,
            sigs: &sigs,
            main,
            vars: Vec::new(),
            is_main: i == main,
            returns: m.returns,
            params: m.params.len(),
            framed: false,
        };
        scope.method(m)?;
    }
    Ok(main)
}

struct Scope<'a> {
    names: &'a BTreeMap<Vec<u8>, usize>,
    sigs: &'a [Sig],
    main: usize,
    vars: Vec<Vec<u8>>,
    is_main: bool,
    returns: bool,
    params: usize,
    /// Whether the code so far has written a frame of its own (a loop, an `if`, a comparison).
    framed: bool,
}

impl Scope<'_> {
    /// Parameters, then the declarations that open the body, then the rest.
    fn method(&mut self, m: &mut Method) -> Result<(), RunError> {
        for p in &mut m.params {
            self.declare(p)?;
        }
        let mut opening = 0;
        for s in &mut m.body {
            let Kind::Declare { var, init } = &mut s.kind else {
                break;
            };
            self.operand(init)?;
            self.declare(var)?;
            opening += 1;
        }
        if self.vars.len() > MAX_LOCALS {
            return Err(error("locals", m.at));
        }
        let rest = m.body.get_mut(opening..).unwrap_or_default();
        self.block(rest, false, false)?;
        m.slots = self.vars.len();
        Ok(())
    }

    /// `after_frame`: the code just before the block's first statement ends in a frame (an `else`).
    fn block(&mut self, body: &mut [Statement], nested: bool, mut after_frame: bool) -> Result<(), RunError> {
        let mut returned = false;
        for s in body {
            if returned {
                return Err(error("unreachable", s.at));
            }
            let at = s.at;
            after_frame = match &mut s.kind {
                Kind::Declare { .. } => return Err(error("declaration-place", at)),
                Kind::PrintInt(op) => self.operand(op).map(|()| false)?,
                Kind::PrintText(_) => false,
                Kind::Assign { var, first, ops } => {
                    self.var(var)?;
                    self.operand(first)?;
                    for (op, operand) in ops.iter_mut() {
                        self.operand(operand)?;
                        self.framed |= op.frames();
                    }
                    false
                }
                Kind::If { cond, then, otherwise } => {
                    self.operand(cond)?;
                    self.block(then, true, false)?;
                    self.framed = true;
                    self.block(otherwise, true, true)?;
                    true
                }
                Kind::While { cond, body } => {
                    if after_frame {
                        return Err(error("loop-placement", at));
                    }
                    self.framed = true;
                    self.operand(cond)?;
                    self.block(body, true, false)?;
                    true
                }
                Kind::Call { target, method, args } => self.call(target.as_mut(), method, args).map(|()| false)?,
                Kind::Read { target } => {
                    let target = target.as_mut().ok_or_else(|| error("undeclared-variable", at))?;
                    self.var(target).map(|()| false)?
                }
                Kind::Return(value) => {
                    self.ret(value.as_mut(), nested, at)?;
                    returned = true;
                    true
                }
            };
        }
        Ok(())
    }

    fn call(&mut self, target: Option<&mut Name>, method: &mut Name, args: &mut [Operand]) -> Result<(), RunError> {
        let index = *self
            .names
            .get(&method.text)
            .ok_or_else(|| error("undeclared-method", method.at))?;
        if index == self.main {
            return Err(error("call-main", method.at));
        }
        let sig = self
            .sigs
            .get(index)
            .ok_or_else(|| error("undeclared-method", method.at))?;
        if sig.params != args.len() {
            return Err(error("arity", method.at));
        }
        method.index = index;
        for arg in args {
            self.operand(arg)?;
        }
        if let Some(target) = target {
            if !sig.returns {
                return Err(error("void-value", target.at));
            }
            self.var(target)?;
        }
        Ok(())
    }

    /// A return: none in main; a value exactly when the method returns one; inside a block, a frame before it
    /// unless the method's variables are all parameters (the frame it copies would lack them).
    fn ret(&mut self, value: Option<&mut Operand>, nested: bool, at: usize) -> Result<(), RunError> {
        if self.is_main {
            return Err(error("return-in-main", at));
        }
        if value.is_some() != self.returns {
            return Err(error("return-value", at));
        }
        if let Some(value) = value {
            self.operand(value)?;
        }
        if nested && !self.framed && self.vars.len() > self.params {
            return Err(error("return-frame", at));
        }
        Ok(())
    }

    fn declare(&mut self, name: &mut Name) -> Result<(), RunError> {
        if self.vars.contains(&name.text) {
            return Err(error("duplicate-variable", name.at));
        }
        name.index = self.vars.len();
        self.vars.push(name.text.clone());
        Ok(())
    }

    fn operand(&mut self, op: &mut Operand) -> Result<(), RunError> {
        match op {
            Operand::Number(_) => Ok(()),
            Operand::Var(name) => self.var(name),
        }
    }

    fn var(&mut self, name: &mut Name) -> Result<(), RunError> {
        let index = self.vars.iter().position(|v| *v == name.text);
        name.index = index.ok_or_else(|| error("undeclared-variable", name.at))?;
        Ok(())
    }
}
