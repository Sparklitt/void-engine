//! The IR: the whole site as one document that every stage feeds.
//!
//! Pure data: no I/O, clock or environment. Words are message ids, sizes integers and
//! ratios exact fractions. The test `tests/schema_agrees.rs` reads an example site and writes the same JSON back.

pub mod behaviour;
pub mod collection;
mod constants;
mod contract;
mod money;
mod personality;
mod site;
mod value;

pub use behaviour::BehaviourError;
pub use contract::{CHILDREN, Contract, ContractError, Place, PropKind, PropSpec, SlotSpec, StateSpec, check};
pub use money::{Money, MoneyFormat};
pub use personality::{ChooseError, choose};
pub use site::{
    Action, Arg, Component, Config, Fetch, Icon, Implementation, MessageRef, Node, Page, Prop, Route, SetState, Site,
    StateRef, TokenValue,
};
pub use value::{Id, IdError, Ratio, RatioError, Rgb, RgbError};
