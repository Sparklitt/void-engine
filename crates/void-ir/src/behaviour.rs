//! What roles mean and what behaviour may do: a role that a target draws as a working
//! element needs the props that make it work, and every action names a component, state, page or endpoint the page
//! and the site have. Checked after the contracts ([`crate::check`]); every refusal names its place (E117 to E130).

use std::collections::BTreeMap;

use crate::{Action, Arg, Component, Contract, Id, MessageRef, Node, Prop, PropKind, Site};

/// The roles a target draws as working elements, as the component contracts name them.
pub mod role {
    /// A container with no meaning of its own.
    pub const GENERIC: &str = "generic";
    /// A link to a page: needs the route prop [`super::prop::TO`].
    pub const LINK: &str = "link";
    /// A form: needs the endpoint prop [`super::prop::ACTION`].
    pub const FORM: &str = "form";
    /// A button: [`super::prop::SUBMIT`] makes it send its form.
    pub const BUTTON: &str = "button";
    /// A text field: needs [`super::prop::LABEL`] and a ref, its field name; holds no children.
    pub const TEXTBOX: &str = "textbox";
    /// A list: holds list items only.
    pub const LIST: &str = "list";
    /// An item of a list.
    pub const LISTITEM: &str = "listitem";
    /// A heading: its contract names its level (E131).
    pub const HEADING: &str = "heading";
    /// Every role named above, for a build to check a contract's role against.
    pub const ALL: [&str; 8] = [GENERIC, LINK, FORM, BUTTON, TEXTBOX, LIST, LISTITEM, HEADING];
}

/// The props a role reads.
pub mod prop {
    /// A link's page.
    pub const TO: &str = "to";
    /// A form's endpoint.
    pub const ACTION: &str = "action";
    /// A button that sends its form.
    pub const SUBMIT: &str = "submit";
    /// A field's accessible name.
    pub const LABEL: &str = "label";
    /// A field that must be filled.
    pub const REQUIRED: &str = "required";
    /// A field's least length, in characters.
    pub const MIN_LENGTH: &str = "min-length";
    /// A field's greatest length, in characters.
    pub const MAX_LENGTH: &str = "max-length";
}

/// Why the site's roles or behaviour cannot work. Ids and names only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BehaviourError {
    /// E117: a contract's role needs a prop of this kind, required (a link its route, a form its endpoint, a text
    /// field its label).
    RoleNeeds {
        /// The kind.
        kind: Id,
        /// The prop.
        prop: &'static str,
        /// Its kind.
        of: PropKind,
    },
    /// E128: a text field's contract has slots (it holds no children).
    Childless {
        /// The kind.
        kind: Id,
    },
    /// E131: a heading's contract names no level or level zero, or another role's contract names one.
    Level {
        /// The kind.
        kind: Id,
    },
    /// E130: a list's slot accepts any kind, or a kind whose role is no list item.
    ListItems {
        /// The kind of the list.
        kind: Id,
    },
    /// E120: two components of a page share a ref.
    RepeatedRef {
        /// The page.
        page: Id,
        /// The ref.
        name: Id,
    },
    /// E128: a text field without a ref, its field name.
    Unnamed {
        /// The page.
        page: Id,
        /// The kind.
        kind: Id,
    },
    /// E118: an instance handles an event its contract does not emit.
    UnknownEvent {
        /// The page.
        page: Id,
        /// The kind.
        kind: Id,
        /// The event.
        event: Id,
    },
    /// E119: an action names a ref the page lacks, or a state its component's contract lacks.
    UnknownRef {
        /// The page.
        page: Id,
        /// The ref.
        name: Id,
        /// The state, for set and toggle.
        state: Option<String>,
    },
    /// E123: an action's component has the wrong role: a form to validate or submit, a list with a template to fill.
    WrongTarget {
        /// The page.
        page: Id,
        /// The ref.
        name: Id,
    },
    /// E121: navigation to a page without a route.
    UnknownRoute {
        /// The page holding the action.
        page: Id,
        /// The page it goes to.
        to: Id,
    },
    /// E122: an endpoint the site's config does not name.
    UnknownEndpoint {
        /// The page.
        page: Id,
        /// The endpoint.
        endpoint: Id,
    },
    /// E124: a message takes a data field outside a template slot.
    FieldOutsideTemplate {
        /// The page.
        page: Id,
        /// The message.
        message: Id,
    },
}

/// Checks every contract's role, then every page's refs, events, actions, endpoints and data fields.
///
/// # Errors
/// The first [`BehaviourError`], contracts then pages in id order.
pub fn check(site: &Site) -> Result<(), BehaviourError> {
    for (kind, contract) in &site.contracts {
        roles_ok(site, kind, contract)?;
    }
    for (page, shown) in &site.pages {
        let mut refs = BTreeMap::new();
        let mut walk = Walk {
            site,
            page,
            refs: &mut refs,
        };
        for node in &shown.body {
            walk.collect(node)?;
        }
        let pass = Pass {
            site,
            page,
            refs: &refs,
        };
        for node in &shown.body {
            pass.node(node, false)?;
        }
    }
    Ok(())
}

fn needs(contract: &Contract, kind: &Id, name: &'static str, of: PropKind) -> Result<(), BehaviourError> {
    match contract.props.get(name) {
        Some(spec) if spec.kind == of && spec.required => Ok(()),
        _ => Err(BehaviourError::RoleNeeds {
            kind: kind.clone(),
            prop: name,
            of,
        }),
    }
}

fn roles_ok(site: &Site, kind: &Id, contract: &Contract) -> Result<(), BehaviourError> {
    let heading = contract.role.as_str() == role::HEADING;
    let leveled = match contract.level {
        None => false,
        Some(0) => return Err(BehaviourError::Level { kind: kind.clone() }),
        Some(_) => true,
    };
    if heading != leveled {
        return Err(BehaviourError::Level { kind: kind.clone() });
    }
    match contract.role.as_str() {
        role::LINK => needs(contract, kind, prop::TO, PropKind::Route),
        role::FORM => needs(contract, kind, prop::ACTION, PropKind::Endpoint),
        role::TEXTBOX => {
            needs(contract, kind, prop::LABEL, PropKind::Message)?;
            if contract.slots.is_empty() {
                Ok(())
            } else {
                Err(BehaviourError::Childless { kind: kind.clone() })
            }
        }
        role::LIST => {
            let items = |k: &Id| site.contracts.get(k).is_some_and(|c| c.role.as_str() == role::LISTITEM);
            if contract
                .slots
                .values()
                .all(|s| !s.kinds.is_empty() && s.kinds.iter().all(items))
            {
                Ok(())
            } else {
                Err(BehaviourError::ListItems { kind: kind.clone() })
            }
        }
        _ => Ok(()),
    }
}

/// Every component of a node and of its children and slots.
fn components<'a>(node: &'a Node, found: &mut Vec<&'a Component>) {
    if let Node::Component(c) = node {
        found.push(c);
        for child in c.children.iter().chain(c.slots.values().flatten()) {
            components(child, found);
        }
    }
}

/// The first pass over a page: its refs, each once, by the component holding it.
struct Walk<'a, 'r> {
    site: &'a Site,
    page: &'a Id,
    refs: &'r mut BTreeMap<Id, &'a Component>,
}

impl<'a> Walk<'a, '_> {
    fn collect(&mut self, node: &'a Node) -> Result<(), BehaviourError> {
        let mut found = Vec::new();
        components(node, &mut found);
        for c in found {
            let textbox = self
                .site
                .contracts
                .get(&c.kind)
                .is_some_and(|k| k.role.as_str() == role::TEXTBOX);
            match &c.name {
                Some(name) if self.refs.insert(name.clone(), c).is_some() => {
                    return Err(BehaviourError::RepeatedRef {
                        page: self.page.clone(),
                        name: name.clone(),
                    });
                }
                None if textbox => {
                    return Err(BehaviourError::Unnamed {
                        page: self.page.clone(),
                        kind: c.kind.clone(),
                    });
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// The second pass: events, actions, endpoints and data fields, knowing every ref of the page.
struct Pass<'a> {
    site: &'a Site,
    page: &'a Id,
    refs: &'a BTreeMap<Id, &'a Component>,
}

impl Pass<'_> {
    fn node(&self, node: &Node, template: bool) -> Result<(), BehaviourError> {
        match node {
            Node::Text(m) => self.message(m, template),
            Node::Slot(_) => Ok(()),
            Node::Component(c) => {
                self.component(c)?;
                for child in &c.children {
                    self.node(child, template)?;
                }
                let contract = self.site.contracts.get(&c.kind);
                for (name, nodes) in &c.slots {
                    let inside = template || contract.and_then(|k| k.slots.get(name)).is_some_and(|s| s.template);
                    for child in nodes {
                        self.node(child, inside)?;
                    }
                }
                Ok(())
            }
        }
    }

    fn message(&self, m: &MessageRef, template: bool) -> Result<(), BehaviourError> {
        if !template && m.args.values().any(|a| matches!(a, Arg::Field(_))) {
            return Err(BehaviourError::FieldOutsideTemplate {
                page: self.page.clone(),
                message: m.id.clone(),
            });
        }
        Ok(())
    }

    fn component(&self, c: &Component) -> Result<(), BehaviourError> {
        for value in c.props.values() {
            match value {
                Prop::Endpoint(e) => self.endpoint(e)?,
                Prop::Message(m) => self.message(m, false)?,
                _ => {}
            }
        }
        let events = self.site.contracts.get(&c.kind).map(|k| &k.events);
        for (event, actions) in &c.on {
            if !events.is_some_and(|e| e.contains(event)) {
                return Err(BehaviourError::UnknownEvent {
                    page: self.page.clone(),
                    kind: c.kind.clone(),
                    event: event.clone(),
                });
            }
            for action in actions {
                self.action(action)?;
            }
        }
        Ok(())
    }

    fn endpoint(&self, endpoint: &Id) -> Result<(), BehaviourError> {
        if self.site.config.endpoints.contains_key(endpoint) {
            Ok(())
        } else {
            Err(BehaviourError::UnknownEndpoint {
                page: self.page.clone(),
                endpoint: endpoint.clone(),
            })
        }
    }

    /// The contract of the component a ref names, with its state when one is given.
    fn target(&self, name: &Id, state: Option<&String>) -> Result<&Contract, BehaviourError> {
        let unknown = || BehaviourError::UnknownRef {
            page: self.page.clone(),
            name: name.clone(),
            state: state.cloned(),
        };
        let c = self.refs.get(name).ok_or_else(unknown)?;
        let contract = self.site.contracts.get(&c.kind).ok_or_else(unknown)?;
        match state {
            Some(s) if !contract.states.contains_key(s) => Err(unknown()),
            _ => Ok(contract),
        }
    }

    fn role(&self, name: &Id, want: &str, template: bool) -> Result<(), BehaviourError> {
        let contract = self.target(name, None)?;
        let has_template = contract.slots.values().any(|s| s.template);
        if contract.role.as_str() == want && (!template || has_template) {
            Ok(())
        } else {
            Err(BehaviourError::WrongTarget {
                page: self.page.clone(),
                name: name.clone(),
            })
        }
    }

    fn action(&self, action: &Action) -> Result<(), BehaviourError> {
        match action {
            Action::Set(s) => self.target(&s.name, Some(&s.state)).map(|_| ()),
            Action::Toggle(s) => self.target(&s.name, Some(&s.state)).map(|_| ()),
            Action::Show(n) | Action::Hide(n) => self.target(n, None).map(|_| ()),
            Action::Validate(n) | Action::Submit(n) => self.role(n, role::FORM, false),
            Action::Fetch(f) => {
                self.endpoint(&f.endpoint)?;
                self.role(&f.fill, role::LIST, true)
            }
            Action::Navigate(to) => {
                if self.site.routes.iter().any(|r| r.page == *to) {
                    Ok(())
                } else {
                    Err(BehaviourError::UnknownRoute {
                        page: self.page.clone(),
                        to: to.clone(),
                    })
                }
            }
        }
    }
}
