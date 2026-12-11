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
//! The framing of the receipt: the 16-byte header, then the seven links, each an
//! 8-byte head and its body, in kind order, each exactly once. What follows
//! link 7 is handed back: a bundle attachments, or nothing.

use alloc::vec::Vec;

use crate::consts::{HEADER_LEN, LINK_COUNT, LINK_HEAD_LEN, MAGIC, MAX_BODY, VERSION};
use crate::error::{Error, Place};
use crate::link::{Link, LINKS};
use crate::read::Reader;

/// One link as its bytes: the head and the body the chain hashes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RawLink<'a> {
    pub link: Link,
    pub head: &'a [u8],
    pub body: &'a [u8],
}

pub struct Frame<'a> {
    pub header: &'a [u8],
    /// The seven links, in kind order.
    pub links: Vec<RawLink<'a>>,
    /// The bytes after link 7.
    pub rest: &'a [u8],
}

fn header(r: &mut Reader<'_>) -> Result<(), Error> {
    if r.fixed::<8>("magic")? != *MAGIC {
        return Err(Error::Magic);
    }
    let version = r.u16("version")?;
    if version != VERSION {
        return Err(Error::Version(version));
    }
    let count = r.u16("link_count")?;
    if count != LINK_COUNT {
        return Err(Error::LinkCount(count));
    }
    match r.u32("reserved")? {
        0 => Ok(()),
        _ => Err(Error::Reserved(Place::Header)),
    }
}

fn link<'a>(r: &mut Reader<'a>, expected: Link) -> Result<RawLink<'a>, Error> {
    let head = r.take(LINK_HEAD_LEN, "link_head")?;
    let mut h = Reader::new(head, Place::Link(expected));
    let found = h.u16("kind")?;
    if found != expected.kind() {
        return Err(Error::Order { expected, found });
    }
    if h.u16("reserved")? != 0 {
        return Err(Error::Reserved(Place::Link(expected)));
    }
    let len = usize::try_from(h.u32("len")?).map_err(|_| Error::BodyTooLong(expected))?;
    if len > MAX_BODY {
        return Err(Error::BodyTooLong(expected));
    }
    let body = r
        .take(len, "body")
        .map_err(|_| Error::CutShort { at: Place::Link(expected), field: "body" })?;
    Ok(RawLink { link: expected, head, body })
}

pub fn split(bytes: &[u8]) -> Result<Frame<'_>, Error> {
    let mut r = Reader::new(bytes, Place::Header);
    let head = r.take(HEADER_LEN, "header")?;
    header(&mut Reader::new(head, Place::Header))?;
    let mut links = Vec::with_capacity(LINKS.len());
    for expected in LINKS {
        links.push(link(&mut r, expected)?);
    }
    Ok(Frame { header: head, links, rest: r.rest() })
}

/// The header every v1 receipt starts with.
pub fn header_bytes() -> [u8; HEADER_LEN] {
    let mut out = [0u8; HEADER_LEN];
    out[..8].copy_from_slice(MAGIC);
    out[8..10].copy_from_slice(&VERSION.to_le_bytes());
    out[10..12].copy_from_slice(&LINK_COUNT.to_le_bytes());
    out
}

/// The head of a link for a body of `len` bytes, refused past MAX_BODY.
pub fn link_head(link: Link, len: usize) -> Result<[u8; LINK_HEAD_LEN], Error> {
    let len = u32::try_from(len).ok().filter(|n| *n as usize <= MAX_BODY);
    let len = len.ok_or(Error::BodyTooLong(link))?;
    let mut out = [0u8; LINK_HEAD_LEN];
    out[..2].copy_from_slice(&link.kind().to_le_bytes());
    out[4..].copy_from_slice(&len.to_le_bytes());
    Ok(out)
}
