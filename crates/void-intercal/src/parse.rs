//! Tokens to statements, as C-INTERCAL's parser recovers them: a statement starts at `DO`, `PLEASE` or a label before
//! one; a body that is no statement is a splat, an error only if it runs. Then what C-INTERCAL refuses before running
//! (Miss Manners' politeness rule, labels) is refused here too.

use crate::constants::parse::{FAWNING_RATIO, LABEL_MAX, LIBRARIES, RUDE_RATIO};
use std::collections::BTreeSet;

use crate::ast::{Body, Statement};
use crate::expr::Cursor;
use crate::lex::{Gerund, Spanned, Tok, Word};

/// Miss Manners (`perpet.c`): a program of more statements than this is checked for politeness.
const POLITENESS_FROM: usize = 2;

/// A program-level refusal: what and where.
pub(crate) type Refusal = (&'static str, usize);

/// Where each statement starts: at `DO`, `PLEASE` or `MAYBE`, or at a label before one, unless that label ends the
/// statement before it (`ABSTAIN FROM (1)`, `REINSTATE (1)`), as yacc would shift it there.
fn starts(toks: &[Spanned]) -> Vec<usize> {
    let mut starts: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        match toks[i].0 {
            Tok::Do { .. } | Tok::Maybe => starts.push(i),
            Tok::Label(_)
                if matches!(toks.get(i + 1), Some((Tok::Do { .. } | Tok::Maybe, _)))
                    && !starts.last().is_some_and(|&s| completes(&toks[s..=i])) =>
            {
                starts.push(i);
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    starts
}

/// Whether a statement ending in a label (after `FROM` or `REINSTATE`) is a whole statement.
fn completes(toks: &[Spanned]) -> bool {
    let n = toks.len();
    n >= 2
        && matches!(toks[n - 2].0, Tok::Word(Word::From | Word::Reinstate))
        && header(toks).is_some_and(|(.., i)| {
            let body: Vec<Tok> = toks[i..].iter().map(|t| t.0).collect();
            let mut c = Cursor {
                toks: &body,
                i: 0,
                too_big: false,
            };
            perform(&mut c).is_some() && c.done()
        })
}

/// A statement's header, `[label] DO|PLEASE [NOT] [%n]`: label, polite, not, chance, and where the body starts.
fn header(toks: &[Spanned]) -> Option<(Option<u64>, bool, bool, bool, usize)> {
    let mut i = 0;
    let label = match toks.first()?.0 {
        Tok::Label(l) => {
            i += 1;
            Some(l)
        }
        _ => None,
    };
    let Tok::Do { polite } = toks.get(i)?.0 else {
        return None;
    };
    i += 1;
    let not = toks.get(i).is_some_and(|t| t.0 == Tok::Not);
    i += usize::from(not);
    let chance = toks.get(i).is_some_and(|t| matches!(t.0, Tok::Chance(_)));
    i += usize::from(chance);
    Some((label, polite, not, chance, i))
}

/// Parses a program and checks what C-INTERCAL checks before running it.
pub(crate) fn program(toks: &[Spanned]) -> Result<Vec<Statement>, Refusal> {
    let starts = starts(toks);
    let mut statements = Vec::new();
    let mut polite = 0;
    // Text before the first statement counts as one for Miss Manners, but C-INTERCAL never runs it.
    let leading = usize::from(!toks.is_empty() && starts.first() != Some(&0));
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).copied().unwrap_or(toks.len());
        let (statement, was_polite) = statement(&toks[start..end])?;
        polite += usize::from(was_polite);
        statements.push(statement);
    }
    manners(statements.len() + leading, polite, toks.last().map_or(0, |t| t.1))?;
    check_labels(&statements)?;
    Ok(statements)
}

/// E079 and E099, with `perpet.c`'s integer arithmetic.
fn manners(count: usize, polite: usize, at: usize) -> Result<(), Refusal> {
    if count <= POLITENESS_FROM {
        return Ok(());
    }
    if polite == 0 || (count - 1) / polite >= RUDE_RATIO {
        return Err(("insufficiently-polite", at));
    }
    if count / polite < FAWNING_RATIO {
        return Err(("overly-polite", at));
    }
    Ok(())
}

/// One statement: `[label] DO|PLEASE [NOT] [%n] body`; also whether it said `PLEASE`.
fn statement(toks: &[Spanned]) -> Result<(Statement, bool), Refusal> {
    let at = toks[0].1;
    let (label, polite, not, chance, i) = header(toks).ok_or(("unsupported", at))?;
    let body_toks: Vec<Tok> = toks[i..].iter().map(|t| t.0).collect();
    let body = body(&body_toks).map_err(|kind| (kind, at))?;
    if chance && body != Body::Splat {
        return Err(("random", at));
    }
    Ok((Statement { label, not, body, at }, polite))
}

/// A body, a splat if it is none; refused if it is one of the extensions that act from afar (`COME FROM` an
/// expression, `NEXT FROM`, `CREATE`, `WHILE`, `ONCE`, `AGAIN`).
fn body(toks: &[Tok]) -> Result<Body, &'static str> {
    let mut c = Cursor {
        toks,
        i: 0,
        too_big: false,
    };
    if let Some(parsed) = perform(&mut c).filter(|_| c.done()) {
        return if c.too_big { Err("constant-range") } else { Ok(parsed) };
    }
    let extension = |k: usize| {
        let mut c = Cursor {
            toks: &toks[..k],
            i: 0,
            too_big: false,
        };
        perform(&mut c).is_some() && c.done()
    };
    if toks.first() == Some(&Tok::Word(Word::Unsupported))
        || (1..toks.len()).any(|k| matches!(toks[k], Tok::OnceAgain | Tok::Word(Word::Unsupported)) && extension(k))
    {
        return Err("unsupported");
    }
    Ok(Body::Splat)
}

/// The statement body grammar of `parser.y` (the part this interpreter runs).
fn perform(c: &mut Cursor<'_>) -> Option<Body> {
    let body = match c.peek()? {
        Tok::Label(l) => {
            c.i += 1;
            c.eat(Tok::Word(Word::Next))?;
            Body::Next(l)
        }
        Tok::ComeFrom(l) => {
            c.i += 1;
            Body::ComeFrom(l)
        }
        Tok::Word(w) => {
            c.i += 1;
            word(c, w)?
        }
        Tok::Tail | Tok::Hybrid if c.peek_at(2) == Some(Tok::Gets) => {
            let array = c.var(true, false)?;
            c.i += 1;
            let mut dims = vec![c.expr()?];
            while c.eat(Tok::By).is_some() {
                dims.push(c.expr()?);
            }
            Body::Dimension(array, dims)
        }
        _ => {
            let target = c.item(false)?;
            if matches!(target, crate::ast::Item::Array(_)) {
                return None;
            }
            c.eat(Tok::Gets)?;
            Body::Assign(target, c.expr()?)
        }
    };
    Some(body)
}

fn word(c: &mut Cursor<'_>, w: Word) -> Option<Body> {
    Some(match w {
        Word::Forget => Body::Forget(c.expr()?),
        Word::Resume => Body::Resume(c.expr()?),
        Word::Stash => Body::Stash(vars(c)?),
        Word::Retrieve => Body::Retrieve(vars(c)?),
        Word::Ignore => Body::Ignore(vars(c)?),
        Word::Remember => Body::Remember(vars(c)?),
        Word::Abstain | Word::Reinstate => abstain(c, w == Word::Abstain)?,
        Word::ReadOut => Body::ReadOut(items(c, true)?),
        Word::WriteIn => Body::WriteIn(items(c, false)?),
        Word::GiveUp => Body::GiveUp,
        Word::Next | Word::From | Word::Unsupported => return None,
    })
}

/// `ABSTAIN FROM (label)`, `ABSTAIN FROM gerunds`, and the same for `REINSTATE` (no `FROM`); `ABSTAIN expr FROM`
/// is C-INTERCAL's computed abstention, not run here.
fn abstain(c: &mut Cursor<'_>, abstaining: bool) -> Option<Body> {
    if abstaining && c.eat(Tok::Word(Word::From)).is_none() {
        c.expr()?;
        c.eat(Tok::Word(Word::From))?;
        if let Some(Tok::Label(_)) = c.peek() {
            c.i += 1;
        } else {
            gerunds(c)?;
        }
        return Some(Body::Unsupported);
    }
    if let Some(Tok::Label(l)) = c.peek() {
        c.i += 1;
        return Some(if abstaining {
            Body::AbstainLabel(l)
        } else {
            Body::ReinstateLabel(l)
        });
    }
    let list = gerunds(c)?;
    if list.contains(&Gerund::Unsupported) {
        return Some(Body::Unsupported);
    }
    Some(if abstaining {
        Body::AbstainGerunds(list)
    } else {
        Body::ReinstateGerunds(list)
    })
}

fn gerunds(c: &mut Cursor<'_>) -> Option<Vec<Gerund>> {
    let mut list = Vec::new();
    loop {
        let Tok::Gerund(g) = c.peek()? else {
            return None;
        };
        c.i += 1;
        list.push(g);
        if c.eat(Tok::Plus).is_none() {
            return Some(list);
        }
    }
}

fn vars(c: &mut Cursor<'_>) -> Option<Vec<crate::ast::Var>> {
    let mut list = vec![c.var(true, true)?];
    while c.eat(Tok::Plus).is_some() {
        list.push(c.var(true, true)?);
    }
    Some(list)
}

fn items(c: &mut Cursor<'_>, constants: bool) -> Option<Vec<crate::ast::Item>> {
    let mut list = vec![c.item(constants)?];
    while c.eat(Tok::Plus).is_some() {
        list.push(c.item(constants)?);
    }
    Some(list)
}

/// Labels as `checklabel` and `codecheck` want them: in range, once each; every `NEXT`, `ABSTAIN`, `REINSTATE` and
/// `COME FROM` aims at one, and no two `COME FROM`s at the same.
fn check_labels(statements: &[Statement]) -> Result<(), Refusal> {
    let mut defined = BTreeSet::new();
    for s in statements {
        if let Some(l) = s.label {
            if l == 0 || l > LABEL_MAX {
                return Err(("label-range", s.at));
            }
            if !defined.insert(l) {
                return Err(("duplicate-label", s.at));
            }
        }
    }
    let mut come_from = BTreeSet::new();
    for s in statements {
        let (Body::Next(target) | Body::AbstainLabel(target) | Body::ReinstateLabel(target) | Body::ComeFrom(target)) =
            s.body
        else {
            continue;
        };
        if !defined.contains(&target) {
            let library = matches!(s.body, Body::Next(_)) && LIBRARIES.iter().any(|r| r.contains(&target));
            return Err((if library { "system-library" } else { "missing-label" }, s.at));
        }
        if matches!(s.body, Body::ComeFrom(_)) && !come_from.insert(target) {
            return Err(("come-from-shared", s.at));
        }
    }
    Ok(())
}
