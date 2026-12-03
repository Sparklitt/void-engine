//! The sprite writer against SVGs worked out by hand from the SVG path grammar (SVG 1.1 section 8.3): each run of a
//! colour is `M x y h len v 1 h -len z`, one path per colour in key order.

use std::collections::BTreeMap;

use void_sprite::{Sprite, SpriteError, svg};

fn sprite(palette: &[(&str, &str)], rows: &[&str]) -> Sprite {
    Sprite {
        palette: palette
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect::<BTreeMap<_, _>>(),
        rows: rows.iter().map(|r| (*r).to_owned()).collect(),
    }
}

const OPEN_2X2: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 2 2\" width=\"2\" height=\"2\" shape-rendering=\"crispEdges\">";

#[test]
fn each_colour_is_one_path_of_its_pixels() {
    let s = sprite(&[("a", "#ff0000"), ("b", "#00ff0080")], &["ab", "a."]);
    let want = format!(
        "{OPEN_2X2}<path fill=\"#ff0000\" d=\"M0 0h1v1h-1zM0 1h1v1h-1z\"/><path fill=\"#00ff0080\" d=\"M1 0h1v1h-1z\"/></svg>\n"
    );
    assert_eq!(svg(&s), Ok(want));
}

#[test]
fn a_run_of_one_colour_is_one_rectangle() {
    let s = sprite(&[("a", "#000000")], &["aaa."]);
    let got = svg(&s).unwrap();
    assert!(got.contains("d=\"M0 0h3v1h-3z\""), "{got}");
}

#[test]
fn width_counts_characters_not_bytes() {
    let s = sprite(&[("█", "#ffffff")], &["█.", ".█"]);
    let want = format!("{OPEN_2X2}<path fill=\"#ffffff\" d=\"M0 0h1v1h-1zM1 1h1v1h-1z\"/></svg>\n");
    assert_eq!(svg(&s), Ok(want));
}

#[test]
fn an_all_clear_sprite_is_an_empty_picture() {
    let s = sprite(&[], &["..", ".."]);
    assert_eq!(svg(&s), Ok(format!("{OPEN_2X2}</svg>\n")));
}

#[test]
fn bad_sprites_are_refused_with_their_position() {
    let ok = [("a", "#000000")];
    let cases: [(Sprite, SpriteError); 8] = [
        (sprite(&ok, &[]), SpriteError::Empty),
        (sprite(&ok, &[""]), SpriteError::Empty),
        (sprite(&ok, &["aa", "a"]), SpriteError::Ragged { row: 1 }),
        (sprite(&ok, &["a.", "ab"]), SpriteError::Unknown { row: 1, column: 1 }),
        (sprite(&[(".", "#000000")], &["."]), SpriteError::Key { entry: 0 }),
        (
            sprite(&[("a", "#000000"), ("bc", "#000000")], &["a"]),
            SpriteError::Key { entry: 1 },
        ),
        (sprite(&[("a", "#FFFFFF")], &["a"]), SpriteError::Colour { entry: 0 }),
        (sprite(&[("a", "red")], &["a"]), SpriteError::Colour { entry: 0 }),
    ];
    for (s, want) in cases {
        assert_eq!(svg(&s), Err(want));
    }
}

#[test]
fn a_sprite_over_the_budget_is_refused() {
    let side = usize::try_from(void_sprite::constants::SPRITE_SIDE).unwrap();
    let wide = ".".repeat(side + 1);
    assert_eq!(svg(&sprite(&[], &[&wide])), Err(SpriteError::TooLarge));
    let tall: Vec<&str> = vec!["."; side + 1];
    assert_eq!(svg(&sprite(&[], &tall)), Err(SpriteError::TooLarge));
    let edge = ".".repeat(side);
    assert!(svg(&sprite(&[], &[&edge])).is_ok());
}

#[test]
fn a_sprite_reads_from_json_and_refuses_unknown_fields() {
    let s: Sprite = serde_json::from_str(r##"{"palette":{"a":"#010203"},"rows":["a"]}"##).unwrap();
    assert!(svg(&s).unwrap().contains("fill=\"#010203\""));
    assert!(serde_json::from_str::<Sprite>(r#"{"palette":{},"rows":[],"extra":1}"#).is_err());
}
