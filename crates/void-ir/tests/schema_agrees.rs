//! The CUE schema and the Rust types describe one shape: the example generated from the schema
//! reads into a `Site` and writes back as the same JSON value.

use void_ir::Site;

const FIXTURE: &str = include_str!("fixtures/site.json");

#[test]
fn the_cue_example_round_trips_through_the_rust_types() {
    let site: Site = serde_json::from_str(FIXTURE).expect("the CUE example reads as a Site");
    let back = serde_json::to_value(&site).expect("a Site writes as JSON");
    let original: serde_json::Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    assert_eq!(back, original);
}

#[test]
fn a_field_the_schema_lacks_is_refused() {
    let mut value: serde_json::Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    value["config"]["mood"] = serde_json::Value::from("glee");
    assert!(serde_json::from_value::<Site>(value).is_err());
}
