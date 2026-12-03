//! A page laid out as a picture: every component a box outlined in its role's colour, its children
//! stacked inside it, each text a run of bars as long as its characters, wrapped at the box's inner width and aligned
//! to the locale's start edge. Integers only; the sizes are in `crate::constants`.

use crate::constants::{
    PICTURE_ADVANCE, PICTURE_BAR, PICTURE_BORDER, PICTURE_GAP, PICTURE_LINE, PICTURE_MAX_SIDE, PICTURE_PADDING,
    PICTURE_WIDTH,
};
use void_ir::behaviour::{prop, role};
use void_ir::{Component, Node, Page, Prop, Site};
use void_target::{Fault, Words};

/// The colours a picture uses, by index into its palette (`Ink::TOKENS` names their tokens).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Ink {
    /// The page behind everything.
    Ground,
    /// A text's bars.
    Text,
    /// A container's outline.
    Frame,
    /// A control's outline and its text: a link, a button, a text field, a form.
    Control,
    /// A heading's text.
    Heading,
}

impl Ink {
    /// The theme token of each ink, in index order.
    pub(crate) const TOKENS: [&'static str; 5] = [
        "color-bg",
        "color-ink",
        "color-ink-muted",
        "color-accent",
        "color-accent-2",
    ];
}

/// A page's pixels: `width` per row, each an [`Ink`] index.
pub(crate) struct Canvas {
    pub(crate) width: usize,
    pub(crate) pixels: Vec<u8>,
}

impl Canvas {
    pub(crate) fn height(&self) -> usize {
        self.pixels.len() / self.width.max(1)
    }
}

/// Where a box is drawn and in what ink.
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    ink: Ink,
}

/// What a node's place says about its text: inside a heading, inside a control.
#[derive(Clone, Copy, Default)]
struct Ctx {
    heading: bool,
    control: bool,
}

/// A column to stack nodes in: its left edge, its top and its width.
#[derive(Clone, Copy)]
struct Column {
    x: usize,
    y: usize,
    w: usize,
}

struct Layout<'a> {
    site: &'a Site,
    words: &'a dyn Words,
    rtl: bool,
    rects: Vec<Rect>,
}

/// Lays `page` out in the locale of `words`, right to left when `rtl`.
///
/// # Errors
/// [`Fault::UnknownMessage`] when the words lack a message (E116), [`Fault::Size`] when a box has no room inside or
/// the picture passes `pictures.max_side` (E142), and the faults of a site the build should have refused.
pub(crate) fn draw(site: &Site, page: &Page, words: &dyn Words, rtl: bool) -> Result<Canvas, Fault> {
    let width = size(PICTURE_WIDTH)?;
    let pad = size(PICTURE_PADDING)?;
    let mut l = Layout {
        site,
        words,
        rtl,
        rects: Vec::new(),
    };
    let inner = width.checked_sub(2 * pad).ok_or(Fault::Size)?;
    let column = Column {
        x: pad,
        y: pad,
        w: inner,
    };
    let bottom = l.stack(page.body.iter(), column, Ctx::default())?;
    let height = bottom + pad;
    if height > size(PICTURE_MAX_SIDE)? {
        return Err(Fault::Size);
    }
    let mut pixels = vec![Ink::Ground as u8; width * height];
    for r in &l.rects {
        for y in r.y..r.y + r.h {
            let row = y * width;
            pixels[row + r.x..row + r.x + r.w].fill(r.ink as u8);
        }
    }
    Ok(Canvas { width, pixels })
}

/// A constant as a size in pixels.
fn size(n: u64) -> Result<usize, Fault> {
    usize::try_from(n).map_err(|_| Fault::Size)
}

impl Layout<'_> {
    /// Stacks `nodes` down `column`, a gap between two; returns where they end.
    fn stack<'n>(&mut self, nodes: impl Iterator<Item = &'n Node>, column: Column, ctx: Ctx) -> Result<usize, Fault> {
        let gap = size(PICTURE_GAP)?;
        let mut at = column.y;
        for (i, node) in nodes.enumerate() {
            if i > 0 {
                at += gap;
            }
            at = self.node(node, Column { y: at, ..column }, ctx)?;
        }
        Ok(at)
    }

    fn node(&mut self, node: &Node, column: Column, ctx: Ctx) -> Result<usize, Fault> {
        match node {
            Node::Text(m) => {
                let text = self.words.text(m).ok_or(Fault::UnknownMessage)?;
                let ink = if ctx.heading {
                    Ink::Heading
                } else if ctx.control {
                    Ink::Control
                } else {
                    Ink::Text
                };
                self.text(text.chars().count(), column, ink)
            }
            Node::Component(c) => self.component(c, column, ctx),
            Node::Slot(_) => Err(Fault::Slot),
        }
    }

    /// A text of `chars` characters as bars, each line `pictures.line` high, wrapped at the column's width.
    fn text(&mut self, chars: usize, column: Column, ink: Ink) -> Result<usize, Fault> {
        let line = size(PICTURE_LINE)?;
        let bar = size(PICTURE_BAR)?;
        let mut left = chars * size(PICTURE_ADVANCE)?;
        let mut at = column.y;
        while left > 0 {
            let run = left.min(column.w);
            let x = if self.rtl { column.x + column.w - run } else { column.x };
            self.rects.push(Rect {
                x,
                y: at,
                w: run,
                h: bar,
                ink,
            });
            left -= run;
            at += line;
        }
        Ok(at)
    }

    /// A component's outline, `pictures.border` thick, around its children and named slots (a list's template is
    /// not drawn: it is inert until the runtime fills a list).
    fn component(&mut self, c: &Component, column: Column, ctx: Ctx) -> Result<usize, Fault> {
        let contract = self.site.contracts.get(&c.kind).ok_or(Fault::Invalid)?;
        let kind = contract.role.as_str();
        let link = matches!(c.props.get(prop::TO), Some(Prop::Route(_)));
        let control = link || [role::BUTTON, role::TEXTBOX, role::FORM].contains(&kind);
        let border = size(PICTURE_BORDER)?;
        let edge = border + size(PICTURE_PADDING)?;
        let inner = column.w.checked_sub(2 * edge).filter(|n| *n > 0).ok_or(Fault::Size)?;
        let inside = Ctx {
            heading: ctx.heading || kind == role::HEADING,
            control: ctx.control || control,
        };
        let slots = c
            .slots
            .iter()
            .filter(|(name, _)| !contract.slots.get(*name).is_some_and(|s| s.template))
            .flat_map(|(_, nodes)| nodes);
        let within = Column {
            x: column.x + edge,
            y: column.y + edge,
            w: inner,
        };
        let end = self.stack(c.children.iter().chain(slots), within, inside)?;
        let Column { x, y, w } = column;
        let height = end + edge - y;
        let outline = if control { Ink::Control } else { Ink::Frame };
        for (rx, ry, rw, rh) in [
            (x, y, w, border),
            (x, y + height - border, w, border),
            (x, y, border, height),
            (x + w - border, y, border, height),
        ] {
            self.rects.push(Rect {
                x: rx,
                y: ry,
                w: rw,
                h: rh,
                ink: outline,
            });
        }
        Ok(y + height)
    }
}
