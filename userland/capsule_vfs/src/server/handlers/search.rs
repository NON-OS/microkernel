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

use alloc::vec::Vec;
use core::str;

use super::util::split_caller;
use crate::protocol::{encode_response, Request, EINVAL, MAX_WIRE_NAME, OP_SEARCH, SEARCH_PAGED};
use crate::store::Store;

// Clamped on both sides: 200 hits at a 255-byte path stays inside
// MAX_PAYLOAD_BYTES, the full 512 would not.
const SEARCH_MAX_HITS: usize = 200;

pub fn search(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let (_pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return encode_response(OP_SEARCH, req.flags, req.request_id, s, &[]),
    };
    if rest.len() < 9 {
        return encode_response(OP_SEARCH, req.flags, req.request_id, EINVAL, &[]);
    }
    let flags = u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]);
    let max_hits = u32::from_le_bytes([rest[4], rest[5], rest[6], rest[7]]) as usize;
    let n = rest[8] as usize;
    if n == 0 || rest.len() < 9 + n {
        return encode_response(OP_SEARCH, req.flags, req.request_id, EINVAL, &[]);
    }
    let query = match str::from_utf8(&rest[9..9 + n]) {
        Ok(s) => s,
        Err(_) => return encode_response(OP_SEARCH, req.flags, req.request_id, EINVAL, &[]),
    };
    let max_hits = max_hits.min(SEARCH_MAX_HITS);
    let (hits, next) = if flags & SEARCH_PAGED != 0 {
        let tail = &rest[9 + n..];
        let len = tail.first().map_or(0, |&l| usize::from(l));
        let Some(after) = tail.get(1..1 + len).and_then(|a| str::from_utf8(a).ok()) else {
            return encode_response(OP_SEARCH, req.flags, req.request_id, EINVAL, &[]);
        };
        let (hits, next) = store.search_page(query, flags, max_hits, (len > 0).then_some(after));
        (hits, Some(next))
    } else {
        (store.search(query, flags, max_hits), None)
    };
    // A Linux app's files are never a hit, whoever asks (guard.rs).
    let shown = |p: &&str| p.len() <= MAX_WIRE_NAME && !crate::store::owned::hidden(p);
    let sendable: Vec<_> = hits.iter().filter(|(_, _, p)| shown(p)).collect();
    let mut body = Vec::new();
    body.extend_from_slice(&(sendable.len() as u32).to_le_bytes());
    for (kind, line, path) in sendable {
        body.extend_from_slice(&kind.to_le_bytes());
        body.extend_from_slice(&line.to_le_bytes());
        body.push(path.len() as u8);
        body.extend_from_slice(path.as_bytes());
    }
    // A page says where the next one goes on, past every name it examined.
    if let Some(next) = next {
        let next = next.unwrap_or("");
        body.push(next.len() as u8);
        body.extend_from_slice(next.as_bytes());
    }
    encode_response(OP_SEARCH, req.flags, req.request_id, 0, &body)
}
