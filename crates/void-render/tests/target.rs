//! The HTML renderer behind the target port: it passes the shared suite, and writes each route of each locale at
//! its path: `/<path>` for the source locale, `/<tag>/<path>` for the others.

use void_render::Html;
use void_target::Target;
use void_target::conformance::{check, example};

#[test]
fn the_html_target_passes_the_suite() {
    let e = example().expect("the suite's example reads");
    assert_eq!(check(&Html, &e.input()), Ok(()));
}

/// `/<path>` for the source locale, `/<tag>/<path>` for the others, `index.html` in each.
#[test]
fn each_page_goes_where_the_contract_says() {
    let e = example().expect("the suite's example reads");
    let files = Html.render(&e.input()).unwrap_or_default();
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "ar/index.html",
            "ar/not-found/index.html",
            "index.html",
            "not-found/index.html"
        ]
    );
}

/// The `config.not_found` page is also each locale's error page.
#[test]
fn the_error_page_goes_to_each_locale() {
    let mut e = example().expect("the suite's example reads");
    e.site.config.not_found = Some(void_ir::Id::new("missing").unwrap_or_else(|_| unreachable!()));
    let files = Html.render(&e.input()).unwrap_or_default();
    let error: Vec<&str> = files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|p| p.ends_with("404.html"))
        .collect();
    assert_eq!(error, ["404.html", "ar/404.html"]);
    let missing = files.iter().find(|f| f.path == "not-found/index.html");
    let error_page = files.iter().find(|f| f.path == "404.html");
    assert_eq!(missing.map(|f| &f.bytes), error_page.map(|f| &f.bytes));
}
