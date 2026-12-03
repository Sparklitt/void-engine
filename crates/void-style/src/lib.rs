//! The `css` format: one block of custom properties per theme, selected by `data-theme` on the root
//! element, holding also the tokens the stages computed for that theme, then the tokens the stages computed for every
//! theme, then the base rules, which use only `var(--token)`.
//! A theme's value kind follows its name, as the theme's token names type it. Pure: values in, text out.

use std::collections::BTreeMap;

use serde_json::Value;
use void_ir::{Id, Ratio, Rgb, TokenValue};

/// The theme key that is no token: it says whether the browser's own controls are dark.
const DARK: &str = "dark";
/// Token name patterns, in the order they are tried.
const COLOR_PREFIX: &str = "color-";
const FONT_PREFIX: &str = "font-";
const PX_SUFFIX: &str = "-px";
const MS_SUFFIX: &str = "-ms";
const RATIO_SUFFIX: &str = "-ratio";
/// Characters that would end a declaration or a block, or open markup: refused in a font list.
const FONT_FORBIDDEN: [char; 5] = [';', '{', '}', '<', '>'];

/// Why the stylesheet could not be written. Ids only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StyleError {
    /// A theme is not an object of tokens and `dark`.
    Shape {
        /// The theme.
        theme: Id,
    },
    /// A token's value is not of the kind its name says, or its name matches no kind.
    Token {
        /// The theme, or `None` for a computed token.
        theme: Option<Id>,
        /// The token.
        token: String,
    },
    /// Tokens were computed for a theme that does not exist, or a theme lacks a name another has (E37).
    Themed {
        /// The theme.
        theme: Id,
    },
}

/// One theme as a theme file exports it.
pub struct Theme {
    /// Its id, the value of `data-theme`.
    pub id: Id,
    /// The exported object.
    pub value: Value,
}

/// Tokens the stages computed per theme: theme id, then token name.
pub type Themed = BTreeMap<Id, BTreeMap<Id, TokenValue>>;

/// The stylesheet for `themes`, the stages' `computed` and `by_theme` tokens and the `base` rules.
///
/// # Errors
/// [`StyleError`] when a theme or token is not of the shape the schema gives it, or `by_theme` does not give every
/// theme the same names.
pub fn stylesheet(
    themes: &[Theme],
    computed: &BTreeMap<Id, TokenValue>,
    by_theme: &Themed,
    base: &str,
) -> Result<String, StyleError> {
    even(themes, by_theme)?;
    let mut out = String::new();
    for theme in themes {
        let shape = || StyleError::Shape {
            theme: theme.id.clone(),
        };
        let fields = theme.value.as_object().ok_or_else(shape)?;
        let dark = fields.get(DARK).and_then(Value::as_bool).ok_or_else(shape)?;
        out.push_str(":root[data-theme=\"");
        out.push_str(theme.id.as_str());
        out.push_str("\"]{");
        out.push_str(if dark {
            "color-scheme:dark;"
        } else {
            "color-scheme:light;"
        });
        for (name, value) in fields.iter().filter(|(k, _)| *k != DARK) {
            let css = from_theme(name, value).ok_or_else(|| StyleError::Token {
                theme: Some(theme.id.clone()),
                token: name.clone(),
            })?;
            declare(name, &css, &mut out);
        }
        for (name, value) in by_theme.get(&theme.id).into_iter().flatten() {
            let css = css(value).ok_or_else(|| StyleError::Token {
                theme: Some(theme.id.clone()),
                token: name.as_str().to_owned(),
            })?;
            declare(name.as_str(), &css, &mut out);
        }
        out.push_str("}\n");
    }
    if !computed.is_empty() {
        out.push_str(":root{");
        for (name, value) in computed {
            let css = css(value).ok_or_else(|| StyleError::Token {
                theme: None,
                token: name.as_str().to_owned(),
            })?;
            declare(name.as_str(), &css, &mut out);
        }
        out.push_str("}\n");
    }
    out.push_str(base);
    Ok(out)
}

/// E37: when any theme has computed tokens, every theme has them, with the same names, and no other theme does; a
/// theme switch never leaves a `var()` undefined.
fn even(themes: &[Theme], by_theme: &Themed) -> Result<(), StyleError> {
    if let Some(stray) = by_theme.keys().find(|k| !themes.iter().any(|t| t.id == **k)) {
        return Err(StyleError::Themed { theme: stray.clone() });
    }
    let names = |id: &Id| by_theme.get(id).map(|m| m.keys().collect::<Vec<_>>());
    let Some(first) = by_theme.keys().next().and_then(names) else {
        return Ok(());
    };
    match themes.iter().find(|t| names(&t.id).as_ref() != Some(&first)) {
        Some(t) => Err(StyleError::Themed { theme: t.id.clone() }),
        None => Ok(()),
    }
}

fn declare(name: &str, value: &str, out: &mut String) {
    out.push_str("--");
    out.push_str(name);
    out.push(':');
    out.push_str(value);
    out.push(';');
}

/// A theme's tokens, typed as their names say, without `dark`.
///
/// # Errors
/// [`StyleError`] when the theme is no object or a token is not of the kind its name says.
pub fn tokens(theme: &Theme) -> Result<BTreeMap<Id, TokenValue>, StyleError> {
    let fields = theme.value.as_object().ok_or_else(|| StyleError::Shape {
        theme: theme.id.clone(),
    })?;
    let mut out = BTreeMap::new();
    for (name, value) in fields.iter().filter(|(k, _)| *k != DARK) {
        let wrong = || StyleError::Token {
            theme: Some(theme.id.clone()),
            token: name.clone(),
        };
        let token = typed(name, value).ok_or_else(wrong)?;
        out.insert(Id::new(name).map_err(|_| wrong())?, token);
    }
    Ok(out)
}

/// A theme value as the token its name says it is, in CSS.
fn from_theme(name: &str, value: &Value) -> Option<String> {
    css(&typed(name, value)?)
}

/// A theme value as the token its name says it is.
fn typed(name: &str, value: &Value) -> Option<TokenValue> {
    let text = value.as_str();
    let number = || value.as_u64().and_then(|n| u32::try_from(n).ok());
    let token = if name.starts_with(COLOR_PREFIX) {
        TokenValue::Color(Rgb::parse(text?).ok()?)
    } else if name.starts_with(FONT_PREFIX) {
        TokenValue::Font(text?.to_owned())
    } else if name.ends_with(PX_SUFFIX) {
        TokenValue::Px(number()?)
    } else if name.ends_with(MS_SUFFIX) {
        TokenValue::Ms(number()?)
    } else if name.ends_with(RATIO_SUFFIX) {
        TokenValue::Ratio(Ratio::parse(text?).ok()?)
    } else {
        return None;
    };
    Some(token)
}

/// A token's CSS spelling: a ratio stays an exact fraction, as `calc(n / d)`.
fn css(token: &TokenValue) -> Option<String> {
    Some(match token {
        TokenValue::Color(rgb) => String::from(*rgb),
        TokenValue::Px(n) => format!("{n}px"),
        TokenValue::Ms(n) => format!("{n}ms"),
        TokenValue::Ratio(r) => format!("calc({} / {})", r.num(), r.den()),
        TokenValue::Font(f) if f.is_empty() || f.contains(FONT_FORBIDDEN) => return None,
        TokenValue::Font(f) => f.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(s: &str) -> Id {
        Id::new(s).unwrap()
    }

    fn theme(name: &str, value: Value) -> Theme {
        Theme { id: id(name), value }
    }

    #[test]
    fn each_theme_is_a_block_of_custom_properties() {
        let themes = [
            theme(
                "night",
                json!({"dark": true, "color-bg": "#07060d", "font-mono": "'Mono', monospace", "space-base-px": 16,
                       "motion-fast-ms": 120, "space-ratio": "5/4"}),
            ),
            theme("day", json!({"dark": false, "color-bg": "#efe2c6"})),
        ];
        let computed = [(id("space-2-px"), TokenValue::Px(25))].into();
        let by_theme = [
            (id("night"), [(id("space-1-px"), TokenValue::Px(20))].into()),
            (id("day"), [(id("space-1-px"), TokenValue::Px(21))].into()),
        ]
        .into();
        let css = stylesheet(&themes, &computed, &by_theme, "body{color:var(--color-bg)}\n").unwrap();
        assert_eq!(
            css,
            ":root[data-theme=\"night\"]{color-scheme:dark;--color-bg:#07060d;--font-mono:'Mono', monospace;\
             --motion-fast-ms:120ms;--space-base-px:16px;--space-ratio:calc(5 / 4);--space-1-px:20px;}\n\
             :root[data-theme=\"day\"]{color-scheme:light;--color-bg:#efe2c6;--space-1-px:21px;}\n\
             :root{--space-2-px:25px;}\n\
             body{color:var(--color-bg)}\n"
        );
    }

    #[test]
    fn a_value_of_the_wrong_kind_is_refused_by_name() {
        for (token, value) in [
            ("color-bg", json!("red")),
            ("space-base-px", json!(-1)),
            ("space-ratio", json!("10/8")),
            ("font-mono", json!("x;}body{display:none")),
            ("mystery", json!(1)),
        ] {
            let mut v = json!({"dark": true});
            v[token] = value;
            assert_eq!(
                stylesheet(&[theme("t", v)], &BTreeMap::new(), &Themed::new(), ""),
                Err(StyleError::Token {
                    theme: Some(id("t")),
                    token: token.into()
                }),
                "{token}"
            );
        }
        assert_eq!(
            stylesheet(&[theme("t", json!({}))], &BTreeMap::new(), &Themed::new(), ""),
            Err(StyleError::Shape { theme: id("t") })
        );
    }

    /// E37: computed tokens for a theme that does not exist, or a theme left without a name another has.
    #[test]
    fn themed_tokens_must_cover_every_theme_alike() {
        let themes = [
            theme("day", json!({"dark": false})),
            theme("night", json!({"dark": true})),
        ];
        let one = |name: &str| -> BTreeMap<Id, TokenValue> { [(id(name), TokenValue::Px(1))].into() };
        for (by_theme, wrong) in [
            (Themed::from([(id("dusk"), one("a"))]), "dusk"),
            (Themed::from([(id("day"), one("a"))]), "night"),
            (Themed::from([(id("day"), one("a")), (id("night"), one("b"))]), "night"),
        ] {
            assert_eq!(
                stylesheet(&themes, &BTreeMap::new(), &by_theme, ""),
                Err(StyleError::Themed { theme: id(wrong) }),
                "{wrong}"
            );
        }
    }
}
