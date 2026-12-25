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

use alloc::{string::String, vec, vec::Vec};

use crate::wire::{read_u32, HDR_LEN};

// Matches SEARCH_MAX_HITS in the vfs handler; 200 hits at a 255-byte path is
// the largest reply that fits inside MAX_PAYLOAD_BYTES.
const SEARCH_MAX_HITS: u32 = 200;
const HIT_MAX: usize = 4 + 4 + 1 + 255;

pub const SEARCH_NAMES: u32 = 1;
pub const SEARCH_CONTENT: u32 = 2;
pub const SEARCH_CASE: u32 = 4;
/// A page of the search: `search_page` sets it.
const SEARCH_PAGED: u32 = 8;
/// One hit as `search` decodes it: kind, line, path.
pub type Hit = (u32, u32, String);

// Store-wide search. Each hit is (kind, line, path); kind 0 is a file matched
// by name and kind 2 a directory matched by name, both with line 0; kind 1 is
// a content match with a 1-based line number.
pub fn search(
    owner_pid: u32,
    query: &[u8],
    flags: u32,
    max_hits: u32,
) -> Result<Vec<Hit>, &'static str> {
    ask(owner_pid, query, flags & !SEARCH_PAGED, max_hits, None).map(|(hits, _)| hits)
}

/// One page of a store-wide search, as `search` matches: the hits among the
/// files after `after` (None for the first page), and the name the next
/// page goes on after, None once the search is done. Each page ends in a few
/// milliseconds, so a caller shows the hits as they come and may stop
/// between any two pages.
pub fn search_page(
    owner_pid: u32,
    query: &[u8],
    flags: u32,
    max_hits: u32,
    after: Option<&str>,
) -> Result<(Vec<Hit>, Option<String>), &'static str> {
    let after = after.unwrap_or("");
    if after.len() > 255 {
        return Err("vfs query invalid");
    }
    ask(owner_pid, query, flags | SEARCH_PAGED, max_hits, Some(after))
}

fn ask(
    owner_pid: u32,
    query: &[u8],
    flags: u32,
    max_hits: u32,
    after: Option<&str>,
) -> Result<(Vec<Hit>, Option<String>), &'static str> {
    if query.is_empty() || query.len() > 255 {
        return Err("vfs query invalid");
    }
    let max_hits = max_hits.min(SEARCH_MAX_HITS);
    let port = super::resolve::vfs_port();
    let mut body = Vec::with_capacity(14 + query.len() + after.map_or(0, str::len));
    body.extend_from_slice(&owner_pid.to_le_bytes());
    body.extend_from_slice(&flags.to_le_bytes());
    body.extend_from_slice(&max_hits.to_le_bytes());
    body.push(query.len() as u8);
    body.extend_from_slice(query);
    if let Some(after) = after {
        body.push(after.len() as u8);
        body.extend_from_slice(after.as_bytes());
    }
    let mut rx = vec![0u8; HDR_LEN + 8 + SEARCH_MAX_HITS as usize * HIT_MAX + 256];
    let (status, total) = super::call::call(port, super::types::OP_SEARCH, 25, &body, &mut rx)?;
    if status != 0 || total < HDR_LEN + 8 {
        return Err("vfs search failed");
    }
    let count = read_u32(&rx, HDR_LEN + 4)?;
    let mut out = Vec::new();
    let mut off = HDR_LEN + 8;
    for _ in 0..count {
        if off + 9 > total {
            return Err("vfs search malformed");
        }
        let kind = read_u32(&rx, off)?;
        let line = read_u32(&rx, off + 4)?;
        off += 8;
        let n = rx[off] as usize;
        off += 1;
        if off + n > total {
            return Err("vfs search malformed");
        }
        let path = core::str::from_utf8(&rx[off..off + n]).map_err(|_| "vfs search malformed")?;
        out.push((kind, line, String::from(path)));
        off += n;
    }
    if after.is_none() {
        return Ok((out, None));
    }
    let n = *rx.get(off).filter(|_| off < total).ok_or("vfs search malformed")? as usize;
    let next = rx.get(off + 1..off + 1 + n).filter(|_| off + 1 + n <= total);
    let next = core::str::from_utf8(next.ok_or("vfs search malformed")?)
        .map_err(|_| "vfs search malformed")?;
    Ok((out, (n > 0).then(|| String::from(next))))
}
