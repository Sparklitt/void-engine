//! The site document. Every enum is externally tagged (`{"text": ...}`), the shape serde gives them; maps are
//! ordered, so the same site always serialises to the same bytes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Contract, Id, Ratio, Rgb};

/// The whole site: pages, their routes, tokens, settings, icons and the build log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// The pages in navigation order.
    pub routes: Vec<Route>,
    /// Each page by its id.
    pub pages: BTreeMap<Id, Page>,
    /// Computed design values by token name.
    pub tokens: BTreeMap<Id, TokenValue>,
    /// Computed design values that differ per theme: theme id, then token name (a theme's spacing scale).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub themed: BTreeMap<Id, BTreeMap<Id, TokenValue>>,
    /// Build settings.
    pub config: Config,
    /// The icon registry.
    pub icons: BTreeMap<Id, Icon>,
    /// The lines the terminal prints, in order: `logs` joined by the unify stage in stage-id order.
    pub log: Vec<MessageRef>,
    /// Each stage's build-log lines, by stage id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub logs: BTreeMap<Id, Vec<MessageRef>>,
    /// Each component with several implementations, by personality.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<Id, BTreeMap<Id, Implementation>>,
    /// Each component kind's contract, checked by [`crate::check`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub contracts: BTreeMap<Id, Contract>,
}

/// One implementation of a component: the stage that wrote it and the component itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Implementation {
    /// The stage that wrote it.
    pub stage: Id,
    /// What it shows.
    pub component: Component,
}

/// A page's place: its id and its path under each locale's root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// The page shown.
    pub page: Id,
    /// The path, starting and ending with a slash.
    pub path: String,
}

/// One page: its title and its content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// The title, as a message.
    pub title: MessageRef,
    /// The content, top to bottom.
    pub body: Vec<Node>,
}

/// A piece of content: a message, or a component holding more content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Node {
    /// Words, as a message id with its arguments.
    Text(MessageRef),
    /// A component.
    Component(Component),
    /// The component of `Site::components` with this id, in the personality the profile picks.
    Slot(Id),
}

/// A component: its kind, its props and its children.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    /// What it is (`hero`, `footer`); the renderer knows kinds, never stages.
    pub kind: Id,
    /// Its settings by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub props: BTreeMap<String, Prop>,
    /// The content inside it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
    /// The content of the contract's other named slots.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, Vec<Node>>,
    /// Its name on its page, for actions and form fields.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "ref")]
    pub name: Option<Id>,
    /// What each event does, in order.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub on: BTreeMap<Id, Vec<Action>>,
    /// The collection a list shows, filled in by the build and gone from the site it hands on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Box<crate::collection::View>>,
}

/// One action of the closed set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Action {
    /// Sets a state of a component.
    Set(SetState),
    /// Flips a state of a component.
    Toggle(StateRef),
    /// Shows a component.
    Show(Id),
    /// Hides a component.
    Hide(Id),
    /// Goes to a page, by id.
    Navigate(Id),
    /// Checks a form's fields.
    Validate(Id),
    /// Checks a form, then sends it.
    Submit(Id),
    /// Asks an endpoint for JSON and fills a list with the answer.
    Fetch(Fetch),
}

/// A component's state, by the component's name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateRef {
    /// The component's name on the page.
    #[serde(rename = "ref")]
    pub name: Id,
    /// The state.
    pub state: String,
}

/// A state and the value to give it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetState {
    /// The component's name on the page.
    #[serde(rename = "ref")]
    pub name: Id,
    /// The state.
    pub state: String,
    /// Its new value.
    pub value: bool,
}

/// Where to fetch from and which list to fill.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    /// The endpoint, by id (`Config::endpoints`).
    pub endpoint: Id,
    /// The list to fill, by name.
    pub fill: Id,
}

/// A message to show: its id, resolved per locale, and the values of its variables.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageRef {
    /// The message id.
    pub id: Id,
    /// Each variable's value by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, Arg>,
}

/// A message variable's value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Arg {
    /// A number.
    Int(i64),
    /// Another message, shown in place.
    Message(Id),
    /// A field of a data item, filled in by the behaviour runtime.
    Field(String),
    /// An amount of money, shown exactly.
    Money(crate::Money),
}

/// A component setting.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Prop {
    /// Words.
    Message(MessageRef),
    /// A design token by name.
    Token(Id),
    /// A number.
    Int(i64),
    /// An exact fraction.
    Ratio(Ratio),
    /// A switch.
    Bool(bool),
    /// An icon by id.
    Icon(Id),
    /// A link to a page by id.
    Route(Id),
    /// A backend URL by id (`Config::endpoints`).
    Endpoint(Id),
}

/// A computed design value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum TokenValue {
    /// A colour.
    Color(Rgb),
    /// A length in CSS pixels.
    Px(u32),
    /// A duration in milliseconds.
    Ms(u32),
    /// An exact fraction.
    Ratio(Ratio),
    /// A CSS font-family list.
    Font(String),
}

/// An icon: a text glyph or an SVG fragment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Icon {
    /// A character or emoji.
    Glyph(String),
    /// The inside of an `<svg>` element.
    Svg(String),
}

/// Build settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The theme the page starts in.
    pub theme: Id,
    /// The profile picking each component's personality (a profile of the site's own).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Id>,
    /// The page every locale also writes as its error page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_found: Option<Id>,
    /// The component libraries the site lists: folders under its root holding contracts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub libraries: Vec<String>,
    /// The backend URLs actions and forms use, by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub endpoints: BTreeMap<Id, String>,
}
