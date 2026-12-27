// NONOS Operating System (AGPL-3.0-or-later)
//! The tags and text of an XML property list, one at a time. Refused:
//! comments, processing instructions past the first line, a document type
//! with a body, attributes other than those named in `tag`, character
//! references and control characters.

use super::Why;
use std::borrow::Cow;

const FORM: Why = "a property list is not in the form this installer reads";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Open,
    Close,
    /// `<name/>`: opened and closed at once.
    Empty,
}

#[derive(Clone, Copy, Debug)]
pub struct Tag<'a> {
    pub kind: Kind,
    pub name: &'a str,
    pub id: Option<&'a str>,
    pub idref: Option<&'a str>,
}

pub struct Tags<'a> {
    rest: &'a str,
}

impl<'a> Tags<'a> {
    /// At the first element of `text`, past what may stand before it.
    pub fn new(text: &'a str) -> Result<Self, Why> {
        let mut rest = text.trim_ascii_start();
        if let Some(r) = rest.strip_prefix("<?xml ") {
            rest = r.split_once("?>").ok_or(FORM)?.1.trim_ascii_start();
        }
        if let Some(r) = rest.strip_prefix("<!DOCTYPE ") {
            let (body, after) = r.split_once('>').ok_or(FORM)?;
            rest = if body.contains(['[', '<']) { return Err(FORM) } else { after };
        }
        Ok(Tags { rest })
    }

    /// The next tag, with nothing but blanks before it.
    pub fn tag(&mut self) -> Result<Tag<'a>, Why> {
        let r = self.rest.trim_ascii_start().strip_prefix('<').ok_or(FORM)?;
        let (body, after) = r.split_once('>').ok_or(FORM)?;
        self.rest = after;
        if let Some(name) = body.strip_prefix('/') {
            return Ok(Tag { kind: Kind::Close, name: word(name)?, id: None, idref: None });
        }
        let (kind, body) = match body.strip_suffix('/') {
            Some(b) => (Kind::Empty, b.trim_ascii_end()),
            None => (Kind::Open, body),
        };
        let (name, mut attrs) = body.split_once(' ').unwrap_or((body, ""));
        let mut tag = Tag { kind, name: word(name)?, id: None, idref: None };
        while !attrs.is_empty() {
            let (key, r) = attrs.split_once("=\"").ok_or(FORM)?;
            let (value, r) = r.split_once('"').ok_or(FORM)?;
            attrs = r.strip_prefix(' ').unwrap_or(r);
            let slot = match key {
                "ID" => &mut tag.id,
                "IDREF" => &mut tag.idref,
                // How wide a number was in memory, and the plist version.
                "size" if name == "integer" => continue,
                "version" if name == "plist" => continue,
                _ => return Err(FORM),
            };
            if slot.replace(word(value)?).is_some() {
                return Err(FORM);
            }
        }
        Ok(tag)
    }

    /// The text up to the close of `name`, which is read too.
    pub fn text(&mut self, name: &str) -> Result<&'a str, Why> {
        let (text, after) = self.rest.split_once("</").ok_or(FORM)?;
        let after = after.strip_prefix(name).and_then(|r| r.strip_prefix('>')).ok_or(FORM)?;
        if text.contains('<') || text.contains(|c: char| c.is_control() && !"\t\n".contains(c)) {
            return Err(FORM);
        }
        self.rest = after;
        Ok(text)
    }

    /// Nothing but blanks is left.
    pub fn end(&self) -> Result<(), Why> {
        self.rest.trim_ascii().is_empty().then_some(()).ok_or(FORM)
    }
}

fn word(w: &str) -> Result<&str, Why> {
    let ok = !w.is_empty() && w.len() <= 32 && w.bytes().all(|b| b.is_ascii_alphanumeric());
    ok.then_some(w).ok_or(FORM)
}

/// `text` with the five named entities put back.
pub fn unescape(text: &str) -> Result<Cow<'_, str>, Why> {
    let mut parts = text.split('&');
    let first = parts.next().unwrap_or("");
    if first.len() == text.len() {
        return Ok(Cow::Borrowed(text));
    }
    let mut out = String::from(first);
    for p in parts {
        let (name, after) = p.split_once(';').ok_or(FORM)?;
        out.push(match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => return Err(FORM),
        });
        out.push_str(after);
    }
    Ok(Cow::Owned(out))
}
