//! The suite every target passes: it writes files for the example site, in path order, with paths
//! that stay under its folder (E113, E114), the same bytes twice (E115), and it refuses a site whose
//! words are missing instead of writing ids or leaving words out, unless it writes no words at all (E116).
//!
//! The example is the shared example site in two locales, one written right to left.

use std::collections::BTreeMap;

use void_ir::{MessageRef, Site};

use crate::{Fault, File, FileError, Input, Locale, Target, TargetError, Themed, Words, check_files};

const SITE: &str = include_str!("../../void-ir/tests/fixtures/site.json");
const WORDS: &str = include_str!("../fixtures/words.json");
const THEMES: &str = include_str!("../fixtures/themes.json");
/// The example's locales: the source first, then one written right to left.
const LOCALES: [(&str, &str); 2] = [("en", "ltr"), ("ar", "rtl")];
/// The example's published assets and error page, as the build names them.
const STYLESHEET: &str = "/assets/style-0123456789abcdef.css";
const SCRIPT: &str = "/assets/runtime-0123456789abcdef.js";
const BEHAVIOUR: &str = "/assets/behaviour-0123456789abcdef.js";
const ERROR_PAGE: &str = "404.html";

/// Why a target fails the suite.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// It refused the example.
    Render(TargetError),
    /// It wrote nothing for a site with pages.
    Empty,
    /// E113, E114: a path that could leave its folder, or paths out of order.
    Files(FileError),
    /// E115: two runs gave different files.
    NotReproducible,
    /// E116: with no words it still wrote the site, other than with them.
    SilentMessage,
}

/// A locale's words from a table of message ids.
pub struct Table {
    lang: String,
    messages: BTreeMap<String, String>,
}

impl Words for Table {
    fn lang(&self) -> &str {
        &self.lang
    }
    fn text(&self, message: &MessageRef) -> Option<String> {
        self.messages.get(message.id.as_str()).cloned()
    }
}

/// A locale that has no message at all.
struct Mute<'a>(&'a str);

impl Words for Mute<'_> {
    fn lang(&self) -> &str {
        self.0
    }
    fn text(&self, _: &MessageRef) -> Option<String> {
        None
    }
}

/// The example site, its S-expressions and the words of its locales, owned so an [`Input`] can borrow them.
pub struct Example {
    /// The site.
    pub site: Site,
    /// The site as S-expressions.
    pub sexpr: String,
    /// The words of each locale, the source first.
    pub words: Vec<(Table, String)>,
    /// Each theme's own tokens.
    pub themes: Themed,
}

/// The example, read from the IR example and the suite's words; `None` only when a fixture is broken.
#[must_use]
pub fn example() -> Option<Example> {
    let json: serde_json::Value = serde_json::from_str(SITE).ok()?;
    let site = serde_json::from_value(json.clone()).ok()?;
    let sexpr = void_sexpr::to_sexpr(&json).ok()?;
    let mut tables: BTreeMap<String, BTreeMap<String, String>> = serde_json::from_str(WORDS).ok()?;
    let words = LOCALES
        .iter()
        .map(|(lang, dir)| {
            let messages = tables.remove(*lang).unwrap_or_default();
            let table = Table {
                lang: (*lang).to_owned(),
                messages,
            };
            (table, (*dir).to_owned())
        })
        .collect();
    let themes = serde_json::from_str(THEMES).ok()?;
    Some(Example {
        site,
        sexpr,
        words,
        themes,
    })
}

impl Example {
    /// The input every target is given for the example.
    #[must_use]
    pub fn input(&self) -> Input<'_> {
        Input {
            site: &self.site,
            sexpr: &self.sexpr,
            locales: self
                .words
                .iter()
                .map(|(words, dir)| Locale {
                    words,
                    dir: dir.clone(),
                })
                .collect(),
            themes: vec!["void".to_owned(), "parchment".to_owned()],
            theme_tokens: self.themes.clone(),
            stylesheet: Some(STYLESHEET.to_owned()),
            script: Some(SCRIPT.to_owned()),
            behaviour: Some(BEHAVIOUR.to_owned()),
            error_page: ERROR_PAGE.to_owned(),
        }
    }
}

/// Runs the suite on `target` with `input`.
///
/// # Errors
/// The first [`Failure`].
pub fn check(target: &dyn Target, input: &Input) -> Result<(), Failure> {
    let files = target.render(input).map_err(Failure::Render)?;
    if files.is_empty() {
        return Err(Failure::Empty);
    }
    check_files(&files).map_err(Failure::Files)?;
    let again: Vec<File> = target.render(input).map_err(Failure::Render)?;
    if again != files {
        return Err(Failure::NotReproducible);
    }
    let mutes: Vec<Mute> = input.locales.iter().map(|l| Mute(l.words.lang())).collect();
    let silent = Input {
        site: input.site,
        sexpr: input.sexpr,
        locales: mutes
            .iter()
            .zip(&input.locales)
            .map(|(m, l)| Locale {
                words: m,
                dir: l.dir.clone(),
            })
            .collect(),
        themes: input.themes.clone(),
        theme_tokens: input.theme_tokens.clone(),
        stylesheet: input.stylesheet.clone(),
        script: input.script.clone(),
        behaviour: input.behaviour.clone(),
        error_page: input.error_page.clone(),
    };
    match target.render(&silent) {
        Err(TargetError::Page {
            fault: Fault::UnknownMessage,
            ..
        }) => Ok(()),
        // A target that holds no words writes the same files without them.
        Ok(same) if same == files => Ok(()),
        _ => Err(Failure::SilentMessage),
    }
}
