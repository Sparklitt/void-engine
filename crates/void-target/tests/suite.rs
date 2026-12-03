//! The suite catches each way a target can fail it (E113 to E116), on toy targets written to fail one way each.

use std::cell::Cell;

use void_target::conformance::{Failure, check, example};
use void_target::{Fault, File, FileError, Input, Target, TargetError, check_files};

fn file(path: &str) -> File {
    File {
        path: path.to_owned(),
        bytes: vec![],
    }
}

/// Writes these paths, and refuses a site whose words are missing (the source locale's `site-name`).
struct Fixed(Vec<&'static str>);

impl Target for Fixed {
    fn render(&self, input: &Input) -> Result<Vec<File>, TargetError> {
        let name = void_ir::MessageRef {
            id: void_ir::Id::new("site-name").unwrap_or_else(|_| unreachable!()),
            args: std::collections::BTreeMap::new(),
        };
        for locale in &input.locales {
            if locale.words.text(&name).is_none() {
                return Err(TargetError::Page {
                    page: void_ir::Id::new("home").unwrap_or_else(|_| unreachable!()),
                    fault: Fault::UnknownMessage,
                });
            }
        }
        Ok(self.0.iter().map(|p| file(p)).collect())
    }
}

/// Writes a new byte each run.
struct Restless(Cell<u8>);

impl Target for Restless {
    fn render(&self, _: &Input) -> Result<Vec<File>, TargetError> {
        self.0.set(self.0.get().wrapping_add(1));
        Ok(vec![File {
            path: "index.html".to_owned(),
            bytes: vec![self.0.get()],
        }])
    }
}

#[test]
fn a_target_keeping_every_rule_passes() {
    let e = example().expect("the suite's example reads");
    assert_eq!(check(&Fixed(vec!["ar/index.html", "index.html"]), &e.input()), Ok(()));
}

/// E113, E114: a path leaving the folder, two files with one path, paths out of order; and no files at all.
#[test]
fn paths_stay_under_the_folder_in_order() {
    let e = example().expect("the suite's example reads");
    for (paths, want) in [
        (vec!["../index.html"], Failure::Files(FileError::Path(0))),
        (vec!["a.html", "a.html"], Failure::Files(FileError::Order(1))),
        (vec!["b.html", "a.html"], Failure::Files(FileError::Order(1))),
        (vec![], Failure::Empty),
    ] {
        assert_eq!(check(&Fixed(paths), &e.input()), Err(want));
    }
}

/// E115: two runs must give the same bytes.
#[test]
fn a_target_must_be_reproducible() {
    let e = example().expect("the suite's example reads");
    assert_eq!(
        check(&Restless(Cell::new(0)), &e.input()),
        Err(Failure::NotReproducible)
    );
}

/// E116: a target that writes the site with no words at all fails.
#[test]
fn missing_words_must_stop_a_target() {
    /// Writes the site's name, or its id when the words lack it.
    struct Careless;
    impl Target for Careless {
        fn render(&self, input: &Input) -> Result<Vec<File>, TargetError> {
            let name = void_ir::MessageRef {
                id: void_ir::Id::new("site-name").unwrap_or_else(|_| unreachable!()),
                args: std::collections::BTreeMap::new(),
            };
            let words = input.locales.first().and_then(|l| l.words.text(&name));
            Ok(vec![File {
                path: "index.html".to_owned(),
                bytes: words.unwrap_or_else(|| name.id.as_str().to_owned()).into_bytes(),
            }])
        }
    }
    let e = example().expect("the suite's example reads");
    assert_eq!(check(&Careless, &e.input()), Err(Failure::SilentMessage));
}

/// E113: what a path may not be.
#[test]
fn unsafe_paths_are_refused() {
    for bad in [
        "",
        "/index.html",
        "a//b",
        "a/./b",
        "a/../b",
        "A.html",
        "a\\b",
        "é.html",
        "a/",
    ] {
        assert_eq!(check_files(&[file(bad)]), Err(FileError::Path(0)), "{bad:?}");
    }
    for good in ["index.html", "es/not-found/index.html", "assets/style-0a.css", "a_b"] {
        assert_eq!(check_files(&[file(good)]), Ok(()), "{good:?}");
    }
}

#[test]
fn the_example_has_a_right_to_left_locale() {
    let e = example().expect("the suite's example reads");
    let input = e.input();
    let dirs: Vec<(&str, &str)> = input.locales.iter().map(|l| (l.words.lang(), l.dir.as_str())).collect();
    assert_eq!(dirs, [("en", "ltr"), ("ar", "rtl")]);
}
