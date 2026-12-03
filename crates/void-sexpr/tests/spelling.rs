//! The spelling table of the crate docs, value by value, and every way to break it (edge cases E30 to E32).
//! Expected texts are written from the table, not from running the writer.

use serde_json::{Value, json};
use void_sexpr::{ReadError, ReadKind, WriteError, from_sexpr, to_sexpr};

const SPELLINGS: &[(&str, &str)] = &[
    ("null", "null"),
    ("true", "#t"),
    ("false", "#f"),
    ("0", "0"),
    ("-7", "-7"),
    ("18446744073709551615", "18446744073709551615"),
    ("-9223372036854775808", "-9223372036854775808"),
    (r#""""#, r#""""#),
    (r#""say \"hi\" \\ bye""#, r#""say \"hi\" \\ bye""#),
    (r#""a\nb\u0000\u007f""#, r#""a\x0ab\x00\x7f""#),
    (r#""虚無 ☠""#, r#""虚無 ☠""#),
    ("[]", "(vec)"),
    ("[1, [true, null], \"x\"]", r#"(vec 1 (vec #t null) "x")"#),
    ("{}", "(obj)"),
    (
        r#"{"b": 2, "a": {"c": []}}"#,
        r#"(obj ("a" (obj ("c" (vec)))) ("b" 2))"#,
    ),
];

#[test]
fn each_value_has_the_spelling_of_the_table_and_reads_back() {
    for (json_text, sexpr) in SPELLINGS {
        let value: Value = serde_json::from_str(json_text).expect("the table's JSON parses");
        assert_eq!(to_sexpr(&value).as_deref(), Ok(*sexpr), "writing {json_text}");
        assert_eq!(from_sexpr(sexpr).as_ref(), Ok(&value), "reading {sexpr}");
    }
}

/// E31: the IR has no fractional numbers.
#[test]
fn a_fractional_number_is_refused() {
    assert_eq!(to_sexpr(&json!([1.5])), Err(WriteError::NotInteger { depth: 1 }));
    assert_eq!(to_sexpr(&json!(1e3)), Err(WriteError::NotInteger { depth: 0 }));
}

fn nested(depth: usize) -> (Value, String) {
    let mut value = json!(0);
    for _ in 0..depth {
        value = json!([value]);
    }
    (value, format!("{}0{}", "(vec ".repeat(depth), ")".repeat(depth)))
}

/// E30: nesting stops at `SEXPR_DEPTH`, writing and reading alike.
#[test]
fn nesting_deeper_than_the_budget_is_refused() {
    let limit = usize::try_from(void_sexpr::constants::SEXPR_DEPTH).expect("fits");
    let (value, text) = nested(limit);
    assert_eq!(from_sexpr(&text), Ok(value.clone()));
    assert_eq!(to_sexpr(&value), Ok(text));
    let (value, text) = nested(limit + 1);
    assert_eq!(to_sexpr(&value), Err(WriteError::TooDeep { depth: limit + 1 }));
    let at = "(vec ".len() * limit;
    assert_eq!(
        from_sexpr(&text),
        Err(ReadError {
            kind: ReadKind::TooDeep,
            at
        })
    );
}

/// E32: any other spelling of a value is refused at the byte that breaks it.
#[test]
fn another_spelling_is_refused_where_it_breaks() {
    use ReadKind::{BadEscape, BadInteger, End, KeyOrder, RawControl, Trailing, Unexpected, UnknownAtom};
    let cases: &[(&str, ReadKind, usize)] = &[
        ("", End, 0),
        ("(vec 1", End, 6),
        ("\"open", End, 5),
        ("(vec  1)", Unexpected, 5),
        ("( vec)", Unexpected, 1),
        ("(vec 1 )", Unexpected, 7),
        ("(vec)\n", Trailing, 5),
        ("null null", Trailing, 4),
        ("nil", UnknownAtom, 0),
        ("#true", UnknownAtom, 0),
        ("(list 1)", UnknownAtom, 1),
        ("-", UnknownAtom, 0),
        ("1.5", UnknownAtom, 0),
        ("007", BadInteger, 0),
        ("-0", BadInteger, 0),
        ("18446744073709551616", BadInteger, 0),
        ("-9223372036854775809", BadInteger, 0),
        (r#""\n""#, BadEscape, 1),
        (r#""\x41""#, BadEscape, 1),
        (r#""\x0A""#, BadEscape, 1),
        ("\"a\tb\"", RawControl, 2),
        (r#"(obj ("b" 1) ("a" 2))"#, KeyOrder, 14),
        (r#"(obj ("a" 1) ("a" 2))"#, KeyOrder, 14),
        ("(obj (1 2))", Unexpected, 6),
        (r#"(obj "a" 1)"#, Unexpected, 5),
    ];
    for (text, kind, at) in cases {
        assert_eq!(
            from_sexpr(text),
            Err(ReadError { kind: *kind, at: *at }),
            "reading {text:?}"
        );
    }
}
