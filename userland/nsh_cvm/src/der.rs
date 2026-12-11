// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A DER reader for the few certificate fields the check reads (X.690,
//! 8.1 and 10.1): single-byte tags, definite lengths in the shortest form,
//! at most four length bytes, and nothing read past the end.

pub const SEQUENCE: u8 = 0x30;
pub const INTEGER: u8 = 0x02;
pub const BIT_STRING: u8 = 0x03;
pub const OCTET_STRING: u8 = 0x04;
pub const NULL: u8 = 0x05;
pub const OID: u8 = 0x06;
pub const BOOLEAN: u8 = 0x01;

/// The bytes not yet read.
#[derive(Clone, Copy)]
pub struct Der<'a> {
    rest: &'a [u8],
}

/// One element: its tag, its content, and the element whole (tag and
/// length included), which is what a signature covers.
#[derive(Clone, Copy)]
pub struct Tlv<'a> {
    pub tag: u8,
    pub body: &'a [u8],
    pub whole: &'a [u8],
}

impl<'a> Der<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Der { rest: bytes }
    }

    pub fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    /// The tag of the next element, if any.
    pub fn peek(&self) -> Option<u8> {
        self.rest.first().copied()
    }

    /// The next element, whatever its tag.
    pub fn any(&mut self) -> Option<Tlv<'a>> {
        let (&tag, after) = self.rest.split_first()?;
        if tag & 0x1f == 0x1f {
            return None;
        }
        let (&first, after) = after.split_first()?;
        let (len, after) = if first < 0x80 {
            (first as usize, after)
        } else {
            let n = (first & 0x7f) as usize;
            if n == 0 || n > 4 || after.len() < n || after[0] == 0 {
                return None;
            }
            let len = after[..n].iter().fold(0usize, |a, &b| (a << 8) | b as usize);
            if len < 0x80 {
                return None;
            }
            (len, &after[n..])
        };
        if after.len() < len {
            return None;
        }
        let head = self.rest.len() - after.len();
        let whole = &self.rest[..head + len];
        self.rest = &after[len..];
        Some(Tlv { tag, body: &after[..len], whole })
    }

    /// The next element, which must carry `tag`.
    pub fn take(&mut self, tag: u8) -> Option<Tlv<'a>> {
        let t = self.any()?;
        (t.tag == tag).then_some(t)
    }

    /// The content of the next element, which must carry `tag`.
    pub fn body(&mut self, tag: u8) -> Option<&'a [u8]> {
        self.take(tag).map(|t| t.body)
    }

    /// A reader over the content of the next element, which must carry `tag`.
    pub fn inner(&mut self, tag: u8) -> Option<Der<'a>> {
        Some(Der::new(self.body(tag)?))
    }

    /// The next element only if it carries `tag`; nothing is read otherwise.
    pub fn optional(&mut self, tag: u8) -> Option<Tlv<'a>> {
        (self.peek() == Some(tag)).then(|| self.any()).flatten()
    }

    /// The bits of a BIT STRING, which must have no unused bits.
    pub fn bits(&mut self) -> Option<&'a [u8]> {
        match self.body(BIT_STRING)? {
            [0, bits @ ..] => Some(bits),
            _ => None,
        }
    }
}

/// An INTEGER magnitude with its sign byte stripped; None for a negative.
pub fn unsigned(int: &[u8]) -> Option<&[u8]> {
    match int {
        [] => None,
        [b, ..] if b & 0x80 != 0 => None,
        [0, rest @ ..] if !rest.is_empty() => Some(rest),
        _ => Some(int),
    }
}
