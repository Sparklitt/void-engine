//! SVG scrolls: a drawing whose groups are components. The root, in the SVG namespace, names the
//! stage that wrote it (`data-stage`, as every program prints its own), the component it implements
//! (`data-component`) and the personality (`data-personality`); inside, each `<g data-kind="...">` is a
//! component, `data-prop-<key>="<kind>:<value>"` its props (`message`, `token`, `route`, `icon`, `int`, `bool`,
//! `ratio`), and `<text data-message="...">` a text node. Everything else is drawing: walked through, never printed.
//! The words a person reads stay messages: the text an SVG element holds is dropped.
//!
//! Prints `{"site":{"components":{<component>:{<personality>:{"stage":<stage>,"component":...}}}}}`. Every element
//! visited is a step (E01). A document type declaration is refused (E45). Pure.

mod constants;
use crate::constants::PROP_KINDS;

mod xml;

use void_stage::{Budget, Interpreter, Meter, Ran, RunError};
use xml::Element;

/// The namespace that makes a root element an SVG drawing (SVG 1.1, section 5.1).
const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
const PROP_PREFIX: &str = "data-prop-";

/// The SVG scroll reader.
#[derive(Clone, Copy, Debug, Default)]
pub struct Svg;

impl Interpreter for Svg {
    fn run(&self, program: &[u8], _input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let text = std::str::from_utf8(program).map_err(|e| error("not-utf8", e.valid_up_to()))?;
        let root = xml::parse(text).map_err(|(kind, at)| error(kind, at))?;
        if root.attr("xmlns") != Some(SVG_NAMESPACE) {
            return Err(error("root", root.at));
        }
        let stage = id_attr(&root, "data-stage")?;
        let component = id_attr(&root, "data-component")?;
        let personality = id_attr(&root, "data-personality")?;
        let mut meter = Meter::new(budget);
        let mut found = Vec::new();
        nodes(&root.children, &mut meter, &mut found)?;
        let [only] = found.as_slice() else {
            return Err(error("one-component", root.at));
        };
        if !only.starts_with("{\"component\":") {
            return Err(error("one-component", root.at));
        }
        let inner = &only["{\"component\":".len()..only.len() - 1];
        let out = format!(
            "{{\"site\":{{\"components\":{{\"{component}\":{{\"{personality}\":{{\"stage\":\"{stage}\",\"component\":{inner}}}}}}}}}}}"
        );
        meter.emit(out.as_bytes())?;
        Ok(meter.finish())
    }
}

fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}

/// An id as the IR spells one: a lowercase letter, then lowercase letters, digits and hyphens.
fn is_id(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn id_attr<'a>(el: &'a Element, name: &str) -> Result<&'a str, RunError> {
    el.attr(name).filter(|v| is_id(v)).ok_or(error("id", el.at))
}

/// The IR nodes among `elements`, in document order: groups and texts; other elements are looked through.
fn nodes(elements: &[Element], meter: &mut Meter, out: &mut Vec<String>) -> Result<(), RunError> {
    for el in elements {
        meter.step()?;
        if el.name == "g" && el.attr("data-kind").is_some() {
            out.push(component(el, meter)?);
        } else if el.name == "text" && el.attr("data-message").is_some() {
            out.push(format!("{{\"text\":{{\"id\":\"{}\"}}}}", id_attr(el, "data-message")?));
        } else {
            nodes(&el.children, meter, out)?;
        }
    }
    Ok(())
}

fn component(el: &Element, meter: &mut Meter) -> Result<String, RunError> {
    let kind = id_attr(el, "data-kind")?;
    let mut props = Vec::new();
    for (name, value) in &el.attrs {
        if let Some(key) = name.strip_prefix(PROP_PREFIX) {
            props.push(format!("\"{key}\":{}", prop(key, value).ok_or(error("prop", el.at))?));
        }
    }
    let mut children = Vec::new();
    nodes(&el.children, meter, &mut children)?;
    let props = if props.is_empty() {
        String::new()
    } else {
        format!(",\"props\":{{{}}}", props.join(","))
    };
    Ok(format!(
        "{{\"component\":{{\"kind\":\"{kind}\"{props},\"children\":[{}]}}}}",
        children.join(",")
    ))
}

/// A prop's JSON from `<kind>:<value>`; `None` when the key, kind or value is not one the IR takes.
fn prop(key: &str, value: &str) -> Option<String> {
    let (kind, v) = value.split_once(':')?;
    if !is_id(key) || !PROP_KINDS.contains(&kind) {
        return None;
    }
    match kind {
        "int" => v.parse::<i64>().ok().map(|n| format!("{{\"int\":{n}}}")),
        "bool" => matches!(v, "true" | "false").then(|| format!("{{\"bool\":{v}}}")),
        "ratio" => {
            let (a, b) = v.split_once('/')?;
            let whole = |s: &str| s.parse::<u64>().ok().filter(|n| *n > 0 && !s.starts_with('0'));
            (whole(a).is_some() && whole(b).is_some()).then(|| format!("{{\"ratio\":\"{v}\"}}"))
        }
        "message" => is_id(v).then(|| format!("{{\"message\":{{\"id\":\"{v}\"}}}}")),
        _ => is_id(v).then(|| format!("{{\"{kind}\":\"{v}\"}}")),
    }
}
