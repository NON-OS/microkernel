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
//! Reading one object out of a pack, without reading the rest.

extern crate alloc;

use alloc::vec::Vec;

use crate::object::ObjectKind;
use crate::oid::ObjectId;
use crate::zlib::{decompress_prefix, InflateError, MAX_INFLATED};

use super::super::delta::apply;
use super::super::entry::parse as parse_entry;
use super::super::error::PackError;
use super::super::window::Window;
use super::chain::chain;
use super::HEADER_MAX;

/// The object at `offset`, with its delta chain resolved.
///
/// The chain is walked to its base first, reading only entry headers, and the
/// deltas are then applied from the base forward. Recursing instead would
/// hold every intermediate object alive at once, which on a large pack costs
/// several times the pack itself.
///
/// A reference delta names its base by id rather than position, which cannot
/// be followed without an index, so `find` is asked where that id lives.
pub fn read_at<W, F>(
    pack: &W,
    offset: usize,
    find: &F,
    _depth: u32,
) -> Result<(ObjectKind, Vec<u8>), PackError>
where
    W: Window + ?Sized,
    F: Fn(&ObjectId) -> Option<usize>,
{
    let (mut links, kind) = chain(pack, offset, find)?;

    // The base is last, so walk back applying each delta onto the running
    // content. Only that content and one delta are alive at any moment.
    let mut content = inflate_at(pack, links.pop().ok_or(PackError::MissingBase)?)?;
    while let Some(delta_at) = links.pop() {
        let raw = inflate_at(pack, delta_at)?;
        content = apply(&content, &raw)?;
    }
    Ok((kind, content))
}

/// The body of the entry at `offset`, inflated, and exactly the size its
/// header declares.
///
/// Only a window of the pack is read: the header, then the compressed body
/// up to a bound past the most zlib's deflate makes of that many bytes. A
/// valid stream that runs past the window (another encoder's, or stored
/// blocks padded out) is read again with the window doubled, up to the end
/// of the pack, so no valid entry is refused for its length.
fn inflate_at<W: Window + ?Sized>(pack: &W, offset: usize) -> Result<Vec<u8>, PackError> {
    let head = pack.window(offset as u64, HEADER_MAX)?;
    let mut at = 0;
    let (_entry, size) = parse_entry(&head, &mut at)?;
    if size > MAX_INFLATED as u64 {
        return Err(PackError::Corrupt);
    }
    let size = size as usize;
    let body = offset as u64 + at as u64;
    let mut bound = size.saturating_add(size / 1024).saturating_add(128);
    loop {
        let w = pack.window(body, bound)?;
        match decompress_prefix(&w) {
            Ok((raw, _used)) if raw.len() == size => return Ok(raw),
            Ok(_) => return Err(PackError::Corrupt),
            Err(InflateError::Truncated) if w.len() == bound => bound = bound.saturating_mul(2),
            Err(_) => return Err(PackError::Corrupt),
        }
    }
}
