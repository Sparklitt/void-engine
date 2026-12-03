//! Component contracts: what each kind of component takes, holds, emits and says, and the check of
//! every instance in the site against its kind's contract. Every refusal names the place, the kind and the prop or
//! slot (E101 to E107).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Component, Id, Node, Prop, Site};

/// The slot that is a component's own `children` list; every other slot is an entry of its `slots`.
pub const CHILDREN: &str = "children";

/// What one kind of component takes and does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    /// Each prop it takes, by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub props: BTreeMap<String, PropSpec>,
    /// Each place for children, by name ([`CHILDREN`] is the `children` list).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, SlotSpec>,
    /// The events it emits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Id>,
    /// Each state it keeps, by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<String, StateSpec>,
    /// Its accessibility role (one of [`crate::behaviour::role::ALL`]).
    pub role: Id,
    /// The messages it shows whatever its instance sets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<Id>,
    /// A heading's level, from one (E131); no other role has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
}

/// A prop a contract takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropSpec {
    /// Its kind.
    pub kind: PropKind,
    /// Whether every instance sets it; only `true` is written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
}

/// The kinds of [`Prop`], spelt as its variants are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PropKind {
    /// [`Prop::Message`].
    Message,
    /// [`Prop::Token`].
    Token,
    /// [`Prop::Int`].
    Int,
    /// [`Prop::Ratio`].
    Ratio,
    /// [`Prop::Bool`].
    Bool,
    /// [`Prop::Icon`].
    Icon,
    /// [`Prop::Route`].
    Route,
    /// [`Prop::Endpoint`].
    Endpoint,
}

impl PropKind {
    /// The kind of a prop value.
    #[must_use]
    pub fn of(prop: &Prop) -> Self {
        match prop {
            Prop::Message(_) => Self::Message,
            Prop::Token(_) => Self::Token,
            Prop::Int(_) => Self::Int,
            Prop::Ratio(_) => Self::Ratio,
            Prop::Bool(_) => Self::Bool,
            Prop::Icon(_) => Self::Icon,
            Prop::Route(_) => Self::Route,
            Prop::Endpoint(_) => Self::Endpoint,
        }
    }
}

/// A place for children a contract has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotSpec {
    /// The component kinds it accepts; any when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<Id>,
    /// Whether it accepts text nodes; only `true` is written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub text: bool,
    /// Whether every instance fills it; only `true` is written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
    /// Whether it holds the template of the items a list is filled with; only `true` is written.
    #[serde(default, skip_serializing_if = "is_false")]
    pub template: bool,
}

/// A state a contract keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateSpec {
    /// The value it starts with.
    pub initial: bool,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if hands a reference"
)]
fn is_false(b: &bool) -> bool {
    !*b
}

/// Where an instance sits: a page, or an implementation of a component with personalities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// A page, by id.
    Page(Id),
    /// An implementation, by component and personality.
    Implementation {
        /// The component of `Site::components`.
        component: Id,
        /// Its personality.
        personality: Id,
    },
    /// A contract's own slot, which names a kind.
    Contract(Id),
}

/// Why an instance breaks its contract. Ids and names only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContractError {
    /// E101: a component kind, or a kind a slot accepts, has no contract.
    UnknownKind {
        /// Where it sits.
        place: Place,
        /// The kind.
        kind: Id,
    },
    /// E102: an instance sets a prop its contract lacks.
    UnknownProp {
        /// Where it sits.
        place: Place,
        /// The kind.
        kind: Id,
        /// The prop.
        prop: String,
    },
    /// E103: an instance lacks a required prop.
    MissingProp {
        /// Where it sits.
        place: Place,
        /// The kind.
        kind: Id,
        /// The prop.
        prop: String,
    },
    /// E104: a prop of another kind than its contract's.
    WrongKind {
        /// Where it sits.
        place: Place,
        /// The kind.
        kind: Id,
        /// The prop.
        prop: String,
        /// What the contract says.
        expected: PropKind,
        /// What the instance holds.
        found: PropKind,
    },
    /// E105: content for a slot the contract lacks (`children` included, and `slots.children`, which no contract
    /// may name).
    UnknownSlot {
        /// Where it sits.
        place: Place,
        /// The kind.
        kind: Id,
        /// The slot.
        slot: String,
    },
    /// E106: a required slot left empty.
    MissingSlot {
        /// Where it sits.
        place: Place,
        /// The kind.
        kind: Id,
        /// The slot.
        slot: String,
    },
    /// E107: a slot holds a kind it does not accept, or words when it takes none.
    Refused {
        /// Where it sits.
        place: Place,
        /// The kind holding the slot.
        kind: Id,
        /// The slot.
        slot: String,
        /// The kind refused; `None` for a text node.
        child: Option<Id>,
    },
}

/// Checks every component of every page and every implementation against `site.contracts`, and every kind a slot
/// accepts. Slots of personalities (`Node::Slot`) are checked where the build fills them.
///
/// # Errors
/// The first [`ContractError`], pages and implementations in id order.
pub fn check(site: &Site) -> Result<(), ContractError> {
    let contracts = &site.contracts;
    for (kind, contract) in contracts {
        for spec in contract.slots.values() {
            for accepted in &spec.kinds {
                if !contracts.contains_key(accepted) {
                    return Err(ContractError::UnknownKind {
                        place: Place::Contract(kind.clone()),
                        kind: accepted.clone(),
                    });
                }
            }
        }
    }
    for (id, page) in &site.pages {
        let place = Place::Page(id.clone());
        for node in &page.body {
            node_ok(contracts, &place, node)?;
        }
    }
    for (component, implementations) in &site.components {
        for (personality, implementation) in implementations {
            let place = Place::Implementation {
                component: component.clone(),
                personality: personality.clone(),
            };
            component_ok(contracts, &place, &implementation.component)?;
        }
    }
    Ok(())
}

fn node_ok(contracts: &BTreeMap<Id, Contract>, place: &Place, node: &Node) -> Result<(), ContractError> {
    match node {
        Node::Component(c) => component_ok(contracts, place, c),
        Node::Text(_) | Node::Slot(_) => Ok(()),
    }
}

fn component_ok(contracts: &BTreeMap<Id, Contract>, place: &Place, c: &Component) -> Result<(), ContractError> {
    let kind = &c.kind;
    let contract = contracts.get(kind).ok_or_else(|| ContractError::UnknownKind {
        place: place.clone(),
        kind: kind.clone(),
    })?;
    props_ok(contract, place, c)?;
    slots_ok(contracts, contract, place, c)
}

fn props_ok(contract: &Contract, place: &Place, c: &Component) -> Result<(), ContractError> {
    let kind = &c.kind;
    for (name, prop) in &c.props {
        let spec = contract.props.get(name).ok_or_else(|| ContractError::UnknownProp {
            place: place.clone(),
            kind: kind.clone(),
            prop: name.clone(),
        })?;
        let found = PropKind::of(prop);
        if found != spec.kind {
            return Err(ContractError::WrongKind {
                place: place.clone(),
                kind: kind.clone(),
                prop: name.clone(),
                expected: spec.kind,
                found,
            });
        }
    }
    if let Some((name, _)) = contract
        .props
        .iter()
        .find(|(name, spec)| spec.required && !c.props.contains_key(*name))
    {
        return Err(ContractError::MissingProp {
            place: place.clone(),
            kind: kind.clone(),
            prop: name.clone(),
        });
    }
    Ok(())
}

fn slots_ok(
    contracts: &BTreeMap<Id, Contract>,
    contract: &Contract,
    place: &Place,
    c: &Component,
) -> Result<(), ContractError> {
    let kind = &c.kind;
    let mut filled: Vec<(&str, &[Node])> = Vec::new();
    if !c.children.is_empty() {
        filled.push((CHILDREN, &c.children));
    }
    for (name, nodes) in &c.slots {
        if name == CHILDREN {
            return Err(ContractError::UnknownSlot {
                place: place.clone(),
                kind: kind.clone(),
                slot: name.clone(),
            });
        }
        filled.push((name, nodes));
    }
    for (name, nodes) in filled {
        let spec = contract.slots.get(name).ok_or_else(|| ContractError::UnknownSlot {
            place: place.clone(),
            kind: kind.clone(),
            slot: name.to_owned(),
        })?;
        for node in nodes {
            if let Err(child) = accepts(spec, node) {
                return Err(ContractError::Refused {
                    place: place.clone(),
                    kind: kind.clone(),
                    slot: name.to_owned(),
                    child,
                });
            }
            node_ok(contracts, place, node)?;
        }
    }
    for (name, spec) in &contract.slots {
        let empty = if name == CHILDREN {
            c.children.is_empty()
        } else {
            c.slots.get(name).is_none_or(Vec::is_empty)
        };
        if spec.required && empty {
            return Err(ContractError::MissingSlot {
                place: place.clone(),
                kind: kind.clone(),
                slot: name.clone(),
            });
        }
    }
    Ok(())
}

/// Whether a slot accepts a node; refused, the node's kind, or `None` for words.
fn accepts(spec: &SlotSpec, node: &Node) -> Result<(), Option<Id>> {
    match node {
        Node::Text(_) if !spec.text => Err(None),
        Node::Component(child) if !spec.kinds.is_empty() && !spec.kinds.contains(&child.kind) => {
            Err(Some(child.kind.clone()))
        }
        _ => Ok(()),
    }
}
