//! Renders one page of the IR to HTML, and every page as the [`Html`] target. The input is the IR's S-expressions;
//! the words come from a [`Words`] port, so the renderer holds none and the build resolves them per locale. A second
//! renderer in Guile writes the same bytes (E14): the golden pages in `tests/conformance/` are its output.
//!
//! A text node is its escaped words. A component is a `div` whose class is its kind, with one `data-` attribute per
//! prop in name order: a message is its words, a token `var(--id)`, an integer or ratio its spelling, a switch
//! `true` or `false`, an icon its id, a route the page's path in the page's locale (under `/<tag>` for every locale
//! but the source). A component whose `to` prop is a route is a link instead: an `a` with that `href`.
//! After its children, each named slot of its contract, in name order, is a `div` with `data-slot`. The root element
//! carries the locale's tag and direction, the theme and the locale list; the head links the stylesheet and the
//! runtime ([`Head`]). Pure: no I/O, clock or environment.

use serde::Deserialize;
use void_ir::{Id, Site};
use void_sexpr::ReadError;
use void_target::{Fault, File, Input, Target, TargetError};

mod page;
use page::{Renderer, escape};

pub use void_target::Words;

/// The page file every route path gets.
const INDEX: &str = "index.html";

/// The `html` target: every routed page of every locale, the source locale at the root and the
/// others under their tag, and the `config.not_found` page also as each locale's error page.
pub struct Html;

impl Target for Html {
    fn render(&self, input: &Input) -> Result<Vec<File>, TargetError> {
        let tags: Vec<String> = input.locales.iter().map(|l| l.words.lang().to_owned()).collect();
        let site = input.site;
        let mut files = Vec::new();
        for locale in &input.locales {
            let tag = locale.words.lang();
            let folder = match tags.first() {
                Some(source) if source != tag => format!("{tag}/"),
                _ => String::new(),
            };
            let head = Head {
                dir: locale.dir.clone(),
                locales: tags.clone(),
                themes: input.themes.clone(),
                stylesheet: input.stylesheet.clone(),
                script: input.script.clone(),
                behaviour: input.behaviour.clone(),
            };
            let mut pages: Vec<(&Id, String)> = site
                .routes
                .iter()
                .map(|r| {
                    let path = format!("{folder}{}{INDEX}", r.path.trim_start_matches('/'));
                    (&r.page, path)
                })
                .collect();
            if let Some(page) = &site.config.not_found {
                pages.push((page, format!("{folder}{}", input.error_page)));
            }
            for (page, path) in pages {
                let html = render(input.sexpr, page, locale.words, &head).map_err(|e| target_error(page, e))?;
                files.push(File {
                    path,
                    bytes: html.into_bytes(),
                });
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }
}

fn target_error(page: &Id, e: RenderError) -> TargetError {
    let fault = match e {
        RenderError::Read(_) | RenderError::Shape => return TargetError::Input,
        RenderError::UnknownPage => Fault::UnknownPage,
        RenderError::UnknownRoute => Fault::UnknownRoute,
        RenderError::UnknownMessage => Fault::UnknownMessage,
        RenderError::Slot => Fault::Slot,
        RenderError::UnknownEndpoint => Fault::UnknownEndpoint,
        RenderError::NoContract | RenderError::Unnamed | RenderError::Childless | RenderError::Field => Fault::Invalid,
    };
    TargetError::Page {
        page: page.clone(),
        fault,
    }
}

/// What the root element and the head say besides the words: the locale's direction (E09), every locale tag with
/// the source first, and the themes (the runtime's switches), and the stylesheet and runtime, when the build wrote
/// them.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Head {
    /// `ltr` or `rtl`.
    pub dir: String,
    /// The locale tags, the source locale first.
    pub locales: Vec<String>,
    /// The theme ids the stylesheet defines.
    pub themes: Vec<String>,
    /// The stylesheet's path.
    #[serde(default)]
    pub stylesheet: Option<String>,
    /// The runtime's path.
    #[serde(default)]
    pub script: Option<String>,
    /// The behaviour runtime's path, when the site has behaviour.
    #[serde(default)]
    pub behaviour: Option<String>,
}

/// Why a page could not be rendered. Kinds and positions only, never the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// The text is not an IR S-expression.
    Read(ReadError),
    /// The S-expression reads, but is not a site (a field missing, unknown or of the wrong kind).
    Shape,
    /// The site has no page of that id.
    UnknownPage,
    /// A route prop names a page without a route.
    UnknownRoute,
    /// The words lack a message the page shows.
    UnknownMessage,
    /// A slot is still empty: the build fills slots before rendering (`void_ir::choose`).
    Slot,
    /// A component's kind has no contract: the build checks every instance first (E101).
    NoContract,
    /// An endpoint the site's config does not name (E122).
    UnknownEndpoint,
    /// A text field without a ref, its field name (E128).
    Unnamed,
    /// A text field with children (E128).
    Childless,
    /// A data field outside a text node of a template, or a broken one (E124).
    Field,
}

/// Renders page `page` of the site written in `sexpr`, in the words of `words`, with `head`.
///
/// # Errors
/// [`RenderError`] when the input is not a site, or the page, a route or a message is missing.
pub fn render(sexpr: &str, page: &Id, words: &dyn Words, head: &Head) -> Result<String, RenderError> {
    let value = void_sexpr::from_sexpr(sexpr).map_err(RenderError::Read)?;
    let site: Site = serde_json::from_value(value).map_err(|_| RenderError::Shape)?;
    let shown = site.pages.get(page).ok_or(RenderError::UnknownPage)?;
    let prefix = match head.locales.first() {
        Some(source) if source != words.lang() => format!("/{}", words.lang()),
        _ => String::new(),
    };
    let r = Renderer {
        site: &site,
        words,
        prefix,
    };
    let mut out = String::from("<!doctype html>\n<html lang=\"");
    escape(words.lang(), &mut out);
    out.push_str("\" dir=\"");
    escape(&head.dir, &mut out);
    out.push_str("\" data-theme=\"");
    escape(site.config.theme.as_str(), &mut out);
    out.push_str("\" data-locales=\"");
    escape(&head.locales.join(" "), &mut out);
    out.push_str("\" data-themes=\"");
    escape(&head.themes.join(" "), &mut out);
    out.push_str(
        "\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>",
    );
    escape(&r.text(&shown.title)?, &mut out);
    out.push_str("</title>");
    if let Some(href) = &head.stylesheet {
        out.push_str("<link rel=\"stylesheet\" href=\"");
        escape(href, &mut out);
        out.push_str("\">");
    }
    for src in [&head.script, &head.behaviour].into_iter().flatten() {
        out.push_str("<script src=\"");
        escape(src, &mut out);
        out.push_str("\" defer></script>");
    }
    out.push_str("</head><body>");
    for node in &shown.body {
        r.node(node, &mut out)?;
    }
    out.push_str("</body></html>\n");
    Ok(out)
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for RenderError {}
