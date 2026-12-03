//! The `svg` and `png` targets: every page drawn from one layout as SVG and indexed PNG, so both
//! show the same pixels. Pure: values in, bytes out.

pub mod constants;
mod layout;

use std::collections::BTreeSet;

use void_ir::{Id, Rgb, TokenValue};
use void_target::{Fault, File, Input, Target, TargetError};

use layout::{Canvas, Ink};

/// The vector target.
pub struct Svg;
/// The pixel target.
pub struct Png;

/// The direction of a right-to-left locale (a locale's `dir`).
const RTL: &str = "rtl";

/// The sprite key of each ink, in index order.
const KEYS: [char; Ink::TOKENS.len()] = ['g', 't', 'f', 'c', 'h'];

impl Target for Svg {
    fn render(&self, input: &Input) -> Result<Vec<File>, TargetError> {
        each(input, "svg", |canvas, inks, title| {
            let svg =
                void_sprite::svg_within(&sprite(canvas, inks), constants::PICTURE_MAX_SIDE).map_err(|_| Fault::Size)?;
            Ok(titled(&svg, title).into_bytes())
        })
    }
}

impl Target for Png {
    fn render(&self, input: &Input) -> Result<Vec<File>, TargetError> {
        each(input, "png", |canvas, inks, _| encode(canvas, inks))
    }
}

/// Draws every page in every locale and theme and writes each with `write`, in path order.
fn each(
    input: &Input,
    extension: &str,
    write: impl Fn(&Canvas, &[Rgb], &str) -> Result<Vec<u8>, Fault>,
) -> Result<Vec<File>, TargetError> {
    let site = input.site;
    let mut pages: BTreeSet<&Id> = site.routes.iter().map(|r| &r.page).collect();
    pages.extend(&site.config.not_found);
    let mut files = Vec::new();
    for (theme, tokens) in &input.theme_tokens {
        let inks = inks(tokens).ok_or_else(|| TargetError::Theme { theme: theme.clone() })?;
        for locale in &input.locales {
            for page in &pages {
                let fault = |fault| TargetError::Page {
                    page: (*page).clone(),
                    fault,
                };
                let shown = site.pages.get(*page).ok_or_else(|| fault(Fault::UnknownPage))?;
                let canvas = layout::draw(site, shown, locale.words, locale.dir == RTL).map_err(fault)?;
                let title = locale
                    .words
                    .text(&shown.title)
                    .ok_or_else(|| fault(Fault::UnknownMessage))?;
                files.push(File {
                    path: format!(
                        "{}/{}/{}.{extension}",
                        locale.words.lang(),
                        theme.as_str(),
                        page.as_str()
                    ),
                    bytes: write(&canvas, &inks, &title).map_err(fault)?,
                });
            }
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// The colour of each ink in a theme's tokens; `None` when one is missing or not a colour.
fn inks(tokens: &std::collections::BTreeMap<Id, TokenValue>) -> Option<Vec<Rgb>> {
    Ink::TOKENS
        .iter()
        .map(|token| match tokens.get(&Id::new(token).ok()?) {
            Some(TokenValue::Color(rgb)) => Some(*rgb),
            _ => None,
        })
        .collect()
}

/// The canvas as a sprite: one key per ink.
fn sprite(canvas: &Canvas, inks: &[Rgb]) -> void_sprite::Sprite {
    let palette = inks
        .iter()
        .zip(KEYS)
        .map(|(rgb, key)| (key.to_string(), String::from(*rgb)))
        .collect();
    let rows = canvas
        .pixels
        .chunks(canvas.width)
        .map(|row| row.iter().map(|i| KEYS[usize::from(*i)]).collect())
        .collect();
    void_sprite::Sprite { palette, rows }
}

/// The SVG with the page's title as its accessible name: `role="img"` and a `title` element first.
fn titled(svg: &str, title: &str) -> String {
    let mut escaped = String::new();
    for c in title.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            c => escaped.push(c),
        }
    }
    svg.replacen('>', &format!(" role=\"img\"><title>{escaped}</title>"), 1)
}

/// The canvas as an 8-bit indexed PNG, one palette entry per ink.
fn encode(canvas: &Canvas, inks: &[Rgb]) -> Result<Vec<u8>, Fault> {
    let width = u32::try_from(canvas.width).map_err(|_| Fault::Size)?;
    let height = u32::try_from(canvas.height()).map_err(|_| Fault::Size)?;
    let palette: Vec<u8> = inks.iter().flat_map(|rgb| rgb.0).collect();
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(palette);
    let mut writer = encoder.write_header().map_err(|_| Fault::Invalid)?;
    writer.write_image_data(&canvas.pixels).map_err(|_| Fault::Invalid)?;
    writer.finish().map_err(|_| Fault::Invalid)?;
    Ok(out)
}
