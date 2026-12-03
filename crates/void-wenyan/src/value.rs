//! The values a program computes, and what the operators do with them (JavaScript's rules where Wenyan
//! inherits them).

use void_stage::RunError;

use crate::ast::{Arith, Cmp, Func};
use crate::numeral;

/// What `書之` prints between list items, as `@wenyan/cli` prints a list.
const LIST_BETWEEN: &str = "。";

/// A value; a function is the definition it names.
#[derive(Clone, Debug)]
pub enum Value<'p> {
    Num(i64),
    Str(String),
    Bool(bool),
    List(Vec<Value<'p>>),
    Func(&'p Func),
    Nothing,
}

impl Value<'_> {
    /// JavaScript's truthiness, which `若` and `變` use.
    pub fn truthy(&self) -> bool {
        match self {
            Value::Num(n) => *n != 0,
            Value::Str(s) => !s.is_empty(),
            Value::Bool(b) => *b,
            Value::List(_) | Value::Func(_) => true,
            Value::Nothing => false,
        }
    }
}

/// A run-time error, located by the statement that raised it.
pub fn fault(kind: &'static str) -> RunError {
    RunError::Program { kind, at: None }
}

pub fn arith<'p>(op: Arith, a: Value<'p>, b: Value<'p>) -> Result<Value<'p>, RunError> {
    if op == Arith::Add && (matches!(a, Value::Str(_)) || matches!(b, Value::Str(_))) {
        return Ok(Value::Str(js_string(&a)? + &js_string(&b)?));
    }
    let (Value::Num(a), Value::Num(b)) = (a, b) else {
        return Err(fault("type"));
    };
    let overflow = || fault("overflow");
    Ok(Value::Num(match op {
        Arith::Add => a.checked_add(b).ok_or_else(overflow)?,
        Arith::Sub => a.checked_sub(b).ok_or_else(overflow)?,
        Arith::Mul => a.checked_mul(b).ok_or_else(overflow)?,
        Arith::Div | Arith::Rem if b == 0 => return Err(fault("division-by-zero")),
        // JavaScript divides to a fraction, which integers cannot hold: refused.
        Arith::Div if a % b != 0 => return Err(fault("inexact-division")),
        Arith::Div => a.checked_div(b).ok_or_else(overflow)?,
        // The remainder's sign follows the dividend in JavaScript; refused rather than relied on (as E36, E38).
        Arith::Rem if a < 0 || b < 0 => return Err(fault("division-sign")),
        Arith::Rem => a % b,
    }))
}

/// A value as JavaScript's `+` writes it into a string.
pub fn js_string(v: &Value<'_>) -> Result<String, RunError> {
    match v {
        Value::Num(n) => Ok(n.to_string()),
        Value::Str(s) => Ok(s.clone()),
        Value::Bool(b) => Ok(b.to_string()),
        _ => Err(fault("type")),
    }
}

/// A value as `書之` prints it.
pub fn show(v: &Value<'_>) -> Result<String, RunError> {
    match v {
        Value::Num(n) => Ok(numeral::format(*n)),
        Value::Str(s) => Ok(s.clone()),
        Value::Bool(b) => Ok(if *b { "陽" } else { "陰" }.to_owned()),
        Value::List(l) => Ok(l.iter().map(show).collect::<Result<Vec<_>, _>>()?.join(LIST_BETWEEN)),
        Value::Func(_) | Value::Nothing => Err(fault("print-kind")),
    }
}

pub fn compare(a: &Value<'_>, cmp: Cmp, b: &Value<'_>) -> Result<bool, RunError> {
    let ord = match (a, b) {
        (Value::Num(a), Value::Num(b)) => a.cmp(b),
        (Value::Str(a), Value::Str(b)) if matches!(cmp, Cmp::Eq | Cmp::Ne) => a.cmp(b),
        (Value::Bool(a), Value::Bool(b)) if matches!(cmp, Cmp::Eq | Cmp::Ne) => a.cmp(b),
        _ => return Err(fault("type")),
    };
    Ok(match cmp {
        Cmp::Eq => ord.is_eq(),
        Cmp::Ne => ord.is_ne(),
        Cmp::Gt => ord.is_gt(),
        Cmp::Lt => ord.is_lt(),
        Cmp::Le => ord.is_le(),
        Cmp::Ge => ord.is_ge(),
    })
}

pub fn length<'p>(v: &Value<'p>) -> Result<Value<'p>, RunError> {
    let n = match v {
        Value::List(l) => l.len(),
        Value::Str(s) => s.encode_utf16().count(),
        _ => return Err(fault("type")),
    };
    Ok(Value::Num(i64::try_from(n).map_err(|_| fault("overflow"))?))
}

/// Item `i` of a list, counted from one as Wenyan counts.
pub fn list_mut<'a, 'p>(list: &'a mut Value<'p>, i: &Value<'p>) -> Result<&'a mut Value<'p>, RunError> {
    let (Value::List(l), Value::Num(i)) = (list, i) else {
        return Err(fault("type"));
    };
    usize::try_from(*i)
        .ok()
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| l.get_mut(i))
        .ok_or(fault("index"))
}
