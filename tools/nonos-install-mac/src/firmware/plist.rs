// NONOS Operating System (AGPL-3.0-or-later)
//! An XML property list from macOS, read whole or refused: the lists of the
//! restore bundle, and the one inside the trackpad image, which macOS writes
//! with `ID` on a value and `IDREF` where it comes again
//! (AsahiLinux/asahi-installer at 0259acb983e7, asahi_firmware/multitouch.py,
//! load_plist_xml). The values lie in one array and name each other by
//! place, so nothing here recurses and a value that comes again is not
//! copied.

use super::plist_tags::{unescape, Kind, Tag, Tags};
use super::Why;
use std::borrow::Cow;
use std::collections::HashMap;

pub const MAX_DEPTH: usize = 32;
pub const MAX_VALUES: usize = 1 << 21;
pub const MAX_KEYS: usize = 1024;

const FORM: Why = "a property list is not in the form this installer reads";
const LARGE: Why = "a property list is larger than this installer reads";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node<'a> {
    /// In the order written, no key twice.
    Dict(Vec<(Cow<'a, str>, usize)>),
    Array(Vec<usize>),
    Text(Cow<'a, str>),
    /// The digits as written: `number` reads them.
    Integer(&'a str),
    Bool(bool),
    /// The base64 as written: `bytes` reads it.
    Data(&'a str),
    /// A real or a date, which nothing here uses.
    Other,
}

#[derive(Debug)]
pub struct Plist<'a> {
    nodes: Vec<Node<'a>>,
    /// Whether a reference stands somewhere in the value of that place.
    refers: Vec<bool>,
    root: usize,
}

/// A dict or array not closed yet, and the key read for its next value.
struct Open<'a> {
    at: usize,
    name: &'a str,
    key: Option<Cow<'a, str>>,
}

impl<'a> Plist<'a> {
    pub fn parse(text: &'a str) -> Result<Self, Why> {
        let mut tags = Tags::new(text)?;
        let mut out = Plist { nodes: Vec::new(), refers: Vec::new(), root: 0 };
        let mut ids: HashMap<&str, usize> = HashMap::new();
        let mut open: Vec<Open> = Vec::new();
        let mut first = tags.tag()?;
        let wrapped = first.name == "plist" && first.kind == Kind::Open;
        if wrapped {
            first = tags.tag()?;
        }
        let mut next = Some(first);
        loop {
            let t = next.take().map_or_else(|| tags.tag(), Ok)?;
            if t.kind == Kind::Close {
                let o = open.pop().filter(|o| o.name == t.name && o.key.is_none()).ok_or(FORM)?;
                if let Some(up) = open.last() {
                    out.refers[up.at] |= out.refers[o.at];
                }
            } else if let Some(o) = open.last_mut().filter(|o| o.name == "dict" && o.key.is_none())
            {
                if t.name != "key" || t.kind != Kind::Open || t.id.or(t.idref).is_some() {
                    return Err(FORM);
                }
                o.key = Some(unescape(tags.text("key")?)?);
                continue;
            } else {
                let (at, refers) = match t.idref {
                    Some(id) => (out.referred(t, &ids, id, &open)?, true),
                    None => (out.push(&mut tags, t)?, false),
                };
                if let Some(id) = t.id {
                    if t.idref.is_some() || ids.insert(id, at).is_some() {
                        return Err(FORM);
                    }
                }
                match open.last_mut() {
                    Some(o) => out.put(o, at, refers)?,
                    None if refers => return Err(FORM),
                    None => out.root = at,
                }
                if t.kind == Kind::Open && matches!(out.nodes[at], Node::Dict(_) | Node::Array(_)) {
                    open.push(Open { at, name: t.name, key: None });
                    if open.len() > MAX_DEPTH {
                        return Err(LARGE);
                    }
                }
            }
            if open.is_empty() {
                break;
            }
        }
        if wrapped && tags.tag().map(|t| (t.kind, t.name))? != (Kind::Close, "plist") {
            return Err(FORM);
        }
        tags.end()?;
        Ok(out)
    }

    /// The place of the closed value `id` names. One that holds a reference
    /// itself is refused: the source cited gives that no meaning.
    fn referred(
        &self,
        t: Tag,
        ids: &HashMap<&str, usize>,
        id: &str,
        open: &[Open],
    ) -> Result<usize, Why> {
        let at = *ids.get(id).filter(|_| t.kind == Kind::Empty).ok_or(FORM)?;
        let whole = !self.refers[at] && open.iter().all(|o| o.at != at);
        whole.then_some(at).ok_or(FORM)
    }

    /// The value `t` starts, its text read; a dict or array is still empty.
    fn push(&mut self, tags: &mut Tags<'a>, t: Tag<'a>) -> Result<usize, Why> {
        let text = |tags: &mut Tags<'a>| match t.kind {
            Kind::Empty => Ok(""),
            _ => tags.text(t.name),
        };
        let node = match t.name {
            "dict" => Node::Dict(Vec::new()),
            "array" => Node::Array(Vec::new()),
            "string" => Node::Text(unescape(text(tags)?)?),
            "integer" => Node::Integer(text(tags)?),
            "data" => Node::Data(text(tags)?),
            "true" | "false" if text(tags)?.is_empty() => Node::Bool(t.name == "true"),
            "real" | "date" => text(tags).map(|_| Node::Other)?,
            _ => return Err(FORM),
        };
        if self.nodes.len() == MAX_VALUES {
            return Err(LARGE);
        }
        self.nodes.push(node);
        self.refers.push(false);
        Ok(self.nodes.len() - 1)
    }

    /// The value at `at` into the dict or array `o`.
    fn put(&mut self, o: &mut Open<'a>, at: usize, refers: bool) -> Result<(), Why> {
        self.refers[o.at] |= refers;
        match (&mut self.nodes[o.at], o.key.take()) {
            (Node::Dict(d), Some(key)) if d.iter().all(|(k, _)| *k != key) => {
                if d.len() == MAX_KEYS {
                    return Err(LARGE);
                }
                d.push((key, at));
            }
            (Node::Array(a), None) => a.push(at),
            _ => return Err(FORM),
        }
        Ok(())
    }

    pub fn root(&self) -> Value<'_, 'a> {
        Value { list: self, at: self.root }
    }
}

/// One value of a list.
#[derive(Clone, Copy, Debug)]
pub struct Value<'t, 'a> {
    list: &'t Plist<'a>,
    at: usize,
}

impl<'t, 'a> Value<'t, 'a> {
    pub fn node(&self) -> &'t Node<'a> {
        &self.list.nodes[self.at]
    }

    /// Its place in the list: the same for a value that comes again.
    pub fn place(&self) -> usize {
        self.at
    }

    pub fn at(&self, at: usize) -> Self {
        Value { at, ..*self }
    }

    pub fn get(&self, key: &str) -> Option<Self> {
        let Node::Dict(d) = self.node() else { return None };
        d.iter().find(|(k, _)| k == key).map(|&(_, at)| self.at(at))
    }

    pub fn items(&self) -> Option<impl Iterator<Item = Self> + 't> {
        let Node::Array(a) = self.node() else { return None };
        let list = self.list;
        Some(a.iter().map(move |&at| Value { list, at }))
    }

    pub fn text(&self) -> Option<&'t str> {
        match self.node() {
            Node::Text(t) => Some(t),
            _ => None,
        }
    }

    pub fn is_true(&self) -> bool {
        *self.node() == Node::Bool(true)
    }
}

/// A number as macOS writes it, decimal or `0x` hexadecimal, of 32 bits.
pub fn number(digits: &str) -> Option<u32> {
    let (d, base) = digits.strip_prefix("0x").map_or((digits, 10), |d| (d, 16));
    d.bytes().all(|b| b.is_ascii_hexdigit()).then(|| u32::from_str_radix(d, base).ok())?
}

/// The bytes of base64 in blanks and line breaks, padded, no bit left over.
pub fn bytes(base64: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(base64.len() / 4 * 3);
    let (mut held, mut n, mut pads) = (0u32, 0u32, 0u32);
    for c in base64.bytes().filter(|c| !c.is_ascii_whitespace()) {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' if n % 4 >= 2 => 0,
            _ => return None,
        };
        if c != b'=' && pads > 0 {
            return None;
        }
        pads += u32::from(c == b'=');
        held = held << 6 | u32::from(six);
        n += 1;
        if n % 4 == 0 {
            let whole = 3 - pads as usize;
            let b = held.to_be_bytes();
            if b[1 + whole..].iter().any(|&x| x != 0) {
                return None;
            }
            out.extend_from_slice(&b[1..1 + whole]);
            held = 0;
        }
    }
    (n % 4 == 0).then_some(out)
}
