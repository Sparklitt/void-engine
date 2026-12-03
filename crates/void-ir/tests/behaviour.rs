//! Roles and behaviour are checked (E117 to E130) on the CUE example, broken one way per test.

use serde_json::{Value, json};
use void_ir::behaviour::check;
use void_ir::{BehaviourError, Id, PropKind, Site};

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

fn home(v: &mut Value) -> &mut Value {
    &mut v["pages"]["home"]["body"]
}

/// The body's components, by place: 0 hero, 2 the form, 3 the list, 4 the button with every action.
fn at(v: &mut Value, i: usize) -> &mut Value {
    &mut home(v)[i]["component"]
}

#[test]
fn the_example_works() {
    assert_eq!(check(&site(|_| {})), Ok(()));
}

/// E117, E128, E130: a role without what makes it work.
#[test]
fn a_role_needs_its_props() {
    let s = site(|v| {
        v["contracts"]["home"]["props"].as_object_mut().map(|p| p.remove("to"));
    });
    assert_eq!(
        check(&s),
        Err(BehaviourError::RoleNeeds {
            kind: id("home"),
            prop: "to",
            of: PropKind::Route
        })
    );
    let s = site(|v| {
        v["contracts"]["signup"]["props"]["action"] = json!({"kind": "route", "required": true});
    });
    assert_eq!(
        check(&s),
        Err(BehaviourError::RoleNeeds {
            kind: id("signup"),
            prop: "action",
            of: PropKind::Endpoint
        })
    );
    let s = site(|v| v["contracts"]["field"]["slots"] = json!({"children": {"text": true}}));
    assert_eq!(check(&s), Err(BehaviourError::Childless { kind: id("field") }));
    let s = site(|v| v["contracts"]["news"]["slots"]["item"]["kinds"] = json!(["field"]));
    assert_eq!(check(&s), Err(BehaviourError::ListItems { kind: id("news") }));
}

/// E131: WAI-ARIA 1.2 requires `aria-level` on a heading, at least one; no other role here takes a level.
#[test]
fn a_heading_has_a_level() {
    let s = site(|v| {
        v["contracts"]["headline"].as_object_mut().map(|c| c.remove("level"));
    });
    assert_eq!(check(&s), Err(BehaviourError::Level { kind: id("headline") }));
    let s = site(|v| v["contracts"]["headline"]["level"] = json!(0));
    assert_eq!(check(&s), Err(BehaviourError::Level { kind: id("headline") }));
    let s = site(|v| v["contracts"]["footer"]["level"] = json!(2));
    assert_eq!(check(&s), Err(BehaviourError::Level { kind: id("footer") }));
}

/// E120, E128: refs are unique on a page, and a text field has one.
#[test]
fn refs_name_one_component() {
    let s = site(|v| at(v, 4)["ref"] = json!("news"));
    assert_eq!(
        check(&s),
        Err(BehaviourError::RepeatedRef {
            page: id("home"),
            name: id("news")
        })
    );
    let s = site(|v| {
        at(v, 2)["children"][0]["component"]
            .as_object_mut()
            .map(|c| c.remove("ref"));
    });
    assert_eq!(
        check(&s),
        Err(BehaviourError::Unnamed {
            page: id("home"),
            kind: id("field")
        })
    );
}

/// E118, E119: an action names an event the kind has and a ref and state the page has.
#[test]
fn actions_name_what_the_page_has() {
    let s = site(|v| at(v, 3)["on"] = json!({"press": []}));
    assert_eq!(
        check(&s),
        Err(BehaviourError::UnknownEvent {
            page: id("home"),
            kind: id("news"),
            event: id("press")
        })
    );
    let s = site(|v| at(v, 4)["on"]["press"] = json!([{"show": "ghost"}]));
    assert_eq!(
        check(&s),
        Err(BehaviourError::UnknownRef {
            page: id("home"),
            name: id("ghost"),
            state: None
        })
    );
    let s = site(|v| at(v, 4)["on"]["press"] = json!([{"toggle": {"ref": "news", "state": "lost"}}]));
    assert_eq!(
        check(&s),
        Err(BehaviourError::UnknownRef {
            page: id("home"),
            name: id("news"),
            state: Some("lost".into())
        })
    );
}

/// E121, E122, E123: an action's target must take it, and its route and endpoint exist.
#[test]
fn actions_fit_their_targets() {
    let s = site(|v| at(v, 4)["on"]["press"] = json!([{"submit": "news"}]));
    assert_eq!(
        check(&s),
        Err(BehaviourError::WrongTarget {
            page: id("home"),
            name: id("news")
        })
    );
    let s = site(|v| {
        at(v, 3)["on"]["load"] = json!([{"fetch": {"endpoint": "headlines", "fill": "signup"}}]);
    });
    assert_eq!(
        check(&s),
        Err(BehaviourError::WrongTarget {
            page: id("home"),
            name: id("signup")
        })
    );
    let s = site(|v| at(v, 4)["on"]["press"] = json!([{"navigate": "parts"}]));
    assert_eq!(
        check(&s),
        Err(BehaviourError::UnknownRoute {
            page: id("home"),
            to: id("parts")
        })
    );
    let s = site(|v| at(v, 2)["props"]["action"] = json!({"endpoint": "nowhere"}));
    assert_eq!(
        check(&s),
        Err(BehaviourError::UnknownEndpoint {
            page: id("home"),
            endpoint: id("nowhere")
        })
    );
}

/// E124: a data field only inside a template slot.
#[test]
fn data_fields_only_in_templates() {
    let field = json!({"text": {"id": "news-line", "args": {"title": {"field": "title"}}}});
    let s = site(|v| at(v, 3)["children"][0]["component"]["children"] = json!([field]));
    assert_eq!(
        check(&s),
        Err(BehaviourError::FieldOutsideTemplate {
            page: id("home"),
            message: id("news-line")
        })
    );
}
