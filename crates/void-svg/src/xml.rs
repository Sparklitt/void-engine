//! The part of XML 1.0 an SVG drawing needs: elements, attributes, text, comments, processing instructions and
//! CDATA. A document type declaration is refused (`doctype`): it is the door to entity expansion (E45), and a drawing
//! needs none. The five predefined entities and character references are decoded.

use crate::constants::xml::{HEX_RADIX, MAX_DEPTH};

/// An element: its name, attributes in document order, and child elements (text is dropped: words are messages).
#[derive(Debug, Default)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Element>,
    /// Byte offset of the `<` that opens it.
    pub at: usize,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

/// A parse error: its kind and byte offset.
pub type Error = (&'static str, usize);

/// Reads a document's root element.
pub fn parse(text: &str) -> Result<Element, Error> {
    let mut r = Reader { s: text, pos: 0 };
    r.misc()?;
    let root = r.element(0)?;
    r.misc()?;
    if r.pos < text.len() {
        return Err(("trailing", r.pos));
    }
    Ok(root)
}

struct Reader<'a> {
    s: &'a str,
    pos: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.s[self.pos..]
    }

    fn ws(&mut self) {
        let skipped = self.rest().len() - self.rest().trim_start_matches([' ', '\t', '\r', '\n']).len();
        self.pos += skipped;
    }

    /// Skips past `end`, or fails with `kind` at the start.
    fn skip_past(&mut self, end: &str, kind: &'static str) -> Result<(), Error> {
        let i = self.rest().find(end).ok_or((kind, self.pos))?;
        self.pos += i + end.len();
        Ok(())
    }

    /// White space, comments and processing instructions between elements; a doctype is refused.
    fn misc(&mut self) -> Result<(), Error> {
        loop {
            self.ws();
            if self.rest().starts_with("<!--") {
                self.skip_past("-->", "comment")?;
            } else if self.rest().starts_with("<?") {
                self.skip_past("?>", "instruction")?;
            } else if self.rest().starts_with("<!") && !self.rest().starts_with("<![CDATA[") {
                return Err(("doctype", self.pos));
            } else {
                return Ok(());
            }
        }
    }

    fn name(&mut self) -> Result<String, Error> {
        let len = self
            .rest()
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, ':' | '_' | '-' | '.')))
            .unwrap_or(self.rest().len());
        if len == 0 {
            return Err(("name", self.pos));
        }
        let name = self.rest()[..len].to_owned();
        self.pos += len;
        Ok(name)
    }

    fn element(&mut self, depth: usize) -> Result<Element, Error> {
        if depth >= MAX_DEPTH {
            return Err(("depth", self.pos));
        }
        let at = self.pos;
        if !self.rest().starts_with('<') {
            return Err(("element", self.pos));
        }
        self.pos += 1;
        let mut el = Element {
            name: self.name()?,
            at,
            ..Element::default()
        };
        loop {
            self.ws();
            if self.rest().starts_with("/>") {
                self.pos += 2;
                return Ok(el);
            }
            if self.rest().starts_with('>') {
                self.pos += 1;
                break;
            }
            let name = self.name()?;
            if el.attrs.iter().any(|(n, _)| *n == name) {
                return Err(("repeated-attribute", self.pos));
            }
            self.ws();
            if !self.rest().starts_with('=') {
                return Err(("attribute", self.pos));
            }
            self.pos += 1;
            self.ws();
            let value = self.quoted()?;
            el.attrs.push((name, value));
        }
        self.content(&mut el, depth)?;
        Ok(el)
    }

    /// Children, text, comments and CDATA up to the element's end tag.
    fn content(&mut self, el: &mut Element, depth: usize) -> Result<(), Error> {
        loop {
            let next = self.rest().find('<').ok_or(("unclosed", el.at))?;
            decode(&self.rest()[..next], self.pos)?;
            self.pos += next;
            let r = self.rest();
            if r.starts_with("</") {
                self.pos += 2;
                let close = self.name()?;
                self.ws();
                if close != el.name || !self.rest().starts_with('>') {
                    return Err(("mismatched", self.pos));
                }
                self.pos += 1;
                return Ok(());
            } else if r.starts_with("<!--") {
                self.skip_past("-->", "comment")?;
            } else if r.starts_with("<![CDATA[") {
                self.skip_past("]]>", "cdata")?;
            } else if r.starts_with("<?") {
                self.skip_past("?>", "instruction")?;
            } else if r.starts_with("<!") {
                return Err(("doctype", self.pos));
            } else {
                el.children.push(self.element(depth + 1)?);
            }
        }
    }

    fn quoted(&mut self) -> Result<String, Error> {
        let quote = self
            .rest()
            .chars()
            .next()
            .filter(|c| matches!(c, '"' | '\''))
            .ok_or(("attribute", self.pos))?;
        let start = self.pos + 1;
        let len = self.s[start..].find(quote).ok_or(("attribute", self.pos))?;
        let raw = &self.s[start..start + len];
        if raw.contains('<') {
            return Err(("attribute", start));
        }
        self.pos = start + len + 1;
        decode(raw, start)
    }
}

/// Text with its entity and character references replaced.
fn decode(raw: &str, at: usize) -> Result<String, Error> {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let end = rest[i..].find(';').ok_or(("entity", at + raw.len() - rest.len() + i))?;
        let name = &rest[i + 1..i + end];
        let c = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => name
                .strip_prefix("#x")
                .map(|h| u32::from_str_radix(h, HEX_RADIX))
                .or_else(|| name.strip_prefix('#').map(str::parse))
                .and_then(Result::ok)
                .and_then(char::from_u32),
        };
        out.push(c.ok_or(("entity", at + raw.len() - rest.len() + i))?);
        rest = &rest[i + end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}
