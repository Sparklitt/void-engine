//! Every instance is checked against its kind's contract (E101 to E107). The site is the shared example
//! site, which keeps its contracts; each test breaks it one way and expects the refusal its README row names.

use serde_json::{Value, json};
use void_ir::{ContractError, Id, Place, Prop, PropKind, Site, check};

const FIXTURE: &str = include_str!("fixtures/site.json");

#[expect(clippy::expect_used, reason = "a test helper: a broken fixture should stop the test")]
fn site(change: impl FnOnce(&mut Value)) -> Site {
    let mut value: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    change(&mut value);
    serde_json::from_value(value).expect("still a site")
}

#[expect(clippy::expect_used, reason = "a test helper: the tests pass valid ids")]
fn id(s: &str) -> Id {
    Id::new(s).expect("an id")
}

fn home() -> Place {
    Place::Page(id("home"))
}

/// The hero of the home page, as JSON.
fn hero(v: &mut Value) -> &mut Value {
    &mut v["pages"]["home"]["body"][0]["component"]
}

#[test]
fn the_example_keeps_its_contracts() {
    assert_eq!(check(&site(|_| {})), Ok(()));
}

/// E101: a kind with no contract, on a page or accepted by a slot.
#[test]
fn a_kind_without_a_contract_is_refused() {
    let s = site(|v| hero(v)["kind"] = json!("ghost"));
    assert_eq!(
        check(&s),
        Err(ContractError::UnknownKind {
            place: home(),
            kind: id("ghost")
        })
    );
    let s = site(|v| {
        v["contracts"]["hero"]["slots"]["aside"]["kinds"] = json!(["ghost"]);
    });
    assert_eq!(
        check(&s),
        Err(ContractError::UnknownKind {
            place: Place::Contract(id("hero")),
            kind: id("ghost")
        })
    );
}

/// E102, E103, E104: a prop the contract lacks, a required one missing, one of another kind.
#[test]
fn props_follow_the_contract() {
    let s = site(|v| hero(v)["props"]["mood"] = json!({"bool": true}));
    assert_eq!(
        check(&s),
        Err(ContractError::UnknownProp {
            place: home(),
            kind: id("hero"),
            prop: "mood".into()
        })
    );
    let s = site(|v| {
        hero(v)["props"].as_object_mut().map(|p| p.remove("cta"));
    });
    assert_eq!(
        check(&s),
        Err(ContractError::MissingProp {
            place: home(),
            kind: id("hero"),
            prop: "cta".into()
        })
    );
    let s = site(|v| hero(v)["props"]["cta"] = json!({"int": 3}));
    assert_eq!(
        check(&s),
        Err(ContractError::WrongKind {
            place: home(),
            kind: id("hero"),
            prop: "cta".into(),
            expected: PropKind::Message,
            found: PropKind::Int
        })
    );
}

/// E105: content for a slot the contract lacks, children where it takes none, or `slots.children`.
#[test]
fn an_unknown_slot_is_refused() {
    let unknown = |slot: &str, place: Place, kind: &str| ContractError::UnknownSlot {
        place,
        kind: id(kind),
        slot: slot.into(),
    };
    let s = site(|v| hero(v)["slots"]["sidebar"] = json!([]));
    assert_eq!(check(&s), Err(unknown("sidebar", home(), "hero")));
    let s = site(|v| hero(v)["slots"]["children"] = json!([]));
    assert_eq!(check(&s), Err(unknown("children", home(), "hero")));
    let s = site(|v| {
        v["components"]["footer"]["plain"]["component"]["children"] = json!([{"text": {"id": "log-success"}}]);
    });
    let place = Place::Implementation {
        component: id("footer"),
        personality: id("plain"),
    };
    assert_eq!(check(&s), Err(unknown("children", place, "footer")));
}

/// E106: a required slot left empty.
#[test]
fn a_required_slot_must_be_filled() {
    let s = site(|v| hero(v)["children"] = json!([]));
    assert_eq!(
        check(&s),
        Err(ContractError::MissingSlot {
            place: home(),
            kind: id("hero"),
            slot: "children".into()
        })
    );
}

/// E107: a slot holding a kind it does not accept, or words when it takes none.
#[test]
fn a_slot_refuses_what_it_does_not_accept() {
    let refused = |child: Option<&str>| ContractError::Refused {
        place: home(),
        kind: id("hero"),
        slot: "aside".into(),
        child: child.map(id),
    };
    let s = site(|v| {
        hero(v)["slots"]["aside"] = json!([{"component": {"kind": "footer"}}]);
    });
    assert_eq!(check(&s), Err(refused(Some("footer"))));
    let s = site(|v| hero(v)["slots"]["aside"] = json!([{"text": {"id": "brag"}}]));
    assert_eq!(check(&s), Err(refused(None)));
}

/// A slot's children are checked too.
#[test]
fn a_slot_child_breaking_its_contract_is_refused() {
    let s = site(|v| {
        hero(v)["slots"]["aside"][0]["component"]["props"]["to"] = json!({"int": 1});
    });
    assert!(matches!(
        check(&s),
        Err(ContractError::WrongKind { kind, .. }) if kind == id("home")
    ));
}

/// One spelling: a prop kind is written as the variant of the prop it names.
#[test]
fn a_prop_kind_is_spelt_as_its_prop() {
    let props = [
        json!({"message": {"id": "a"}}),
        json!({"token": "a"}),
        json!({"int": 1}),
        json!({"ratio": "1/2"}),
        json!({"bool": true}),
        json!({"icon": "a"}),
        json!({"route": "a"}),
        json!({"endpoint": "a"}),
    ];
    for value in props {
        let prop: Prop = serde_json::from_value(value.clone()).unwrap_or_else(|_| unreachable!());
        let kind = serde_json::to_value(PropKind::of(&prop)).unwrap_or_default();
        let key = value.as_object().and_then(|o| o.keys().next().cloned());
        assert_eq!(kind.as_str(), key.as_deref());
    }
}
