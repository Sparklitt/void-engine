//! The body of a page: each component as the element its contract's role makes it, with its ref,
//! states, actions and props as attributes, then its children and named slots.

use void_ir::behaviour::{prop, role};
use void_ir::{Action, Component, Contract, Id, MessageRef, Node, Prop, Site};
use void_target::{FIELD_CLOSE, FIELD_OPEN, Words};

use crate::RenderError;

pub(crate) struct Renderer<'a> {
    pub(crate) site: &'a Site,
    pub(crate) words: &'a dyn Words,
    /// What every route path starts with in this page's locale: empty for the source locale.
    pub(crate) prefix: String,
}

/// The element a role is drawn as, its implicit role, and the props it reads instead of writing them as `data-`.
struct Element {
    tag: &'static str,
    implicit: &'static str,
    reads: &'static [&'static str],
}

const DIV: Element = Element {
    tag: "div",
    implicit: role::GENERIC,
    reads: &[],
};

fn element(role: &str, link: bool) -> Element {
    match role {
        _ if link => Element {
            tag: "a",
            implicit: role::LINK,
            reads: &[prop::TO],
        },
        role::FORM => Element {
            tag: "form",
            implicit: role::FORM,
            reads: &[prop::ACTION],
        },
        role::BUTTON => Element {
            tag: "button",
            implicit: role::BUTTON,
            reads: &[prop::SUBMIT],
        },
        role::TEXTBOX => Element {
            tag: "input",
            implicit: role::TEXTBOX,
            reads: &[prop::LABEL, prop::REQUIRED, prop::MIN_LENGTH, prop::MAX_LENGTH],
        },
        role::LIST => Element {
            tag: "ul",
            implicit: role::LIST,
            reads: &[],
        },
        role::LISTITEM => Element {
            tag: "li",
            implicit: role::LISTITEM,
            reads: &[],
        },
        _ => DIV,
    }
}

/// Writes ` name="value"`, the value escaped.
fn attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape(value, out);
    out.push('"');
}

impl Renderer<'_> {
    /// A message as plain text, for a title or an attribute: a data field has no place there.
    pub(crate) fn text(&self, message: &MessageRef) -> Result<String, RenderError> {
        let text = self.words.text(message).ok_or(RenderError::UnknownMessage)?;
        if text.contains([FIELD_OPEN, FIELD_CLOSE]) {
            return Err(RenderError::Field);
        }
        Ok(text)
    }

    pub(crate) fn node(&self, node: &Node, out: &mut String) -> Result<(), RenderError> {
        match node {
            Node::Text(message) => {
                let text = self.words.text(message).ok_or(RenderError::UnknownMessage)?;
                fields(&text, out)?;
            }
            Node::Component(component) => self.component(component, out)?,
            Node::Slot(_) => return Err(RenderError::Slot),
        }
        Ok(())
    }

    fn component(&self, c: &Component, out: &mut String) -> Result<(), RenderError> {
        let contract = self.site.contracts.get(&c.kind).ok_or(RenderError::NoContract)?;
        let href = match c.props.get(prop::TO) {
            Some(Prop::Route(id)) => Some(self.route(id)?),
            _ => None,
        };
        let el = element(contract.role.as_str(), href.is_some());
        out.push('<');
        out.push_str(el.tag);
        attr(out, "class", c.kind.as_str());
        if contract.role.as_str() != el.implicit {
            attr(out, "role", contract.role.as_str());
        }
        if let Some(level) = contract.level {
            attr(out, "aria-level", &level.to_string());
        }
        if let Some(href) = &href {
            attr(out, "href", href);
        }
        self.working(c, &el, out)?;
        self.behaviour(c, contract, out)?;
        for (name, value) in &c.props {
            if !el.reads.contains(&name.as_str()) {
                attr(out, &format!("data-{name}"), &self.prop(value)?);
            }
        }
        out.push('>');
        if el.tag == "input" {
            return if c.children.is_empty() && c.slots.is_empty() {
                Ok(())
            } else {
                Err(RenderError::Childless)
            };
        }
        for child in &c.children {
            self.node(child, out)?;
        }
        for (name, nodes) in &c.slots {
            let template = contract.slots.get(name).is_some_and(|s| s.template);
            let tag = if template { "template" } else { "div" };
            out.push('<');
            out.push_str(tag);
            attr(out, "data-slot", name);
            out.push('>');
            for child in nodes {
                self.node(child, out)?;
            }
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
        out.push_str("</");
        out.push_str(el.tag);
        out.push('>');
        Ok(())
    }

    /// The attributes that make a form, a button or a field work without the runtime.
    fn working(&self, c: &Component, el: &Element, out: &mut String) -> Result<(), RenderError> {
        match el.tag {
            "form" => {
                let Some(Prop::Endpoint(e)) = c.props.get(prop::ACTION) else {
                    return Err(RenderError::Shape);
                };
                attr(out, "action", &self.endpoint(e)?);
                attr(out, "method", "post");
            }
            "button" => {
                let submit = matches!(c.props.get(prop::SUBMIT), Some(Prop::Bool(true)));
                attr(out, "type", if submit { "submit" } else { "button" });
            }
            "input" => {
                let name = c.name.as_ref().ok_or(RenderError::Unnamed)?;
                attr(out, "name", name.as_str());
                attr(out, "type", "text");
                if let Some(Prop::Message(m)) = c.props.get(prop::LABEL) {
                    attr(out, "aria-label", &self.text(m)?);
                }
                if matches!(c.props.get(prop::REQUIRED), Some(Prop::Bool(true))) {
                    out.push_str(" required");
                }
                for (key, html) in [(prop::MIN_LENGTH, "minlength"), (prop::MAX_LENGTH, "maxlength")] {
                    if let Some(Prop::Int(n)) = c.props.get(key) {
                        attr(out, html, &n.to_string());
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The ref, each state at its start and each event's actions.
    fn behaviour(&self, c: &Component, contract: &Contract, out: &mut String) -> Result<(), RenderError> {
        if let Some(name) = &c.name {
            attr(out, "data-ref", name.as_str());
        }
        for (state, spec) in &contract.states {
            attr(
                out,
                &format!("data-state-{state}"),
                if spec.initial { "true" } else { "false" },
            );
        }
        for (event, actions) in &c.on {
            let mut text = Vec::new();
            for action in actions {
                text.push(self.action(action)?);
            }
            attr(out, &format!("data-on-{}", event.as_str()), &text.join(" "));
        }
        Ok(())
    }

    /// An action in the runtime's spelling: its name, then its parts joined by `:`, a URL last.
    fn action(&self, action: &Action) -> Result<String, RenderError> {
        Ok(match action {
            Action::Set(s) => format!("set:{}:{}:{}", s.name.as_str(), s.state, s.value),
            Action::Toggle(s) => format!("toggle:{}:{}", s.name.as_str(), s.state),
            Action::Show(n) => format!("show:{}", n.as_str()),
            Action::Hide(n) => format!("hide:{}", n.as_str()),
            Action::Navigate(page) => format!("navigate:{}", self.route(page)?),
            Action::Validate(n) => format!("validate:{}", n.as_str()),
            Action::Submit(n) => format!("submit:{}", n.as_str()),
            Action::Fetch(f) => {
                format!("fetch:{}:{}", f.fill.as_str(), self.endpoint(&f.endpoint)?)
            }
        })
    }

    fn endpoint(&self, id: &Id) -> Result<String, RenderError> {
        self.site
            .config
            .endpoints
            .get(id)
            .cloned()
            .ok_or(RenderError::UnknownEndpoint)
    }

    /// A page's path in this page's locale.
    pub(crate) fn route(&self, id: &Id) -> Result<String, RenderError> {
        let route = self
            .site
            .routes
            .iter()
            .find(|r| r.page == *id)
            .ok_or(RenderError::UnknownRoute)?;
        Ok(format!("{}{}", self.prefix, route.path))
    }

    fn prop(&self, prop: &Prop) -> Result<String, RenderError> {
        Ok(match prop {
            Prop::Message(message) => self.text(message)?,
            Prop::Token(id) => format!("var(--{})", id.as_str()),
            Prop::Int(n) => n.to_string(),
            Prop::Ratio(r) => String::from(*r),
            Prop::Bool(b) => b.to_string(),
            Prop::Icon(id) => id.as_str().to_owned(),
            Prop::Route(id) => self.route(id)?,
            Prop::Endpoint(id) => self.endpoint(id)?,
        })
    }
}

/// Text with its data fields, each an empty `span` the behaviour runtime fills.
fn fields(text: &str, out: &mut String) -> Result<(), RenderError> {
    let mut rest = text;
    while let Some(open) = rest.find(FIELD_OPEN) {
        let (before, after) = rest.split_at(open);
        escape(before, out);
        let after = &after[FIELD_OPEN.len_utf8()..];
        let close = after.find(FIELD_CLOSE).ok_or(RenderError::Field)?;
        let name = &after[..close];
        if name.is_empty() || name.contains(FIELD_OPEN) {
            return Err(RenderError::Field);
        }
        out.push_str("<span");
        attr(out, "data-field", name);
        out.push_str("></span>");
        rest = &after[close + FIELD_CLOSE.len_utf8()..];
    }
    if rest.contains(FIELD_CLOSE) {
        return Err(RenderError::Field);
    }
    escape(rest, out);
    Ok(())
}

/// Escapes the characters HTML gives a meaning in text and in a double-quoted attribute.
pub(crate) fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}
