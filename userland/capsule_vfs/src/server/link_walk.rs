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

//! The links a request names a path through, asked once the gates have let
//! it through as sent. Each is followed for its maker alone (`link_follow.rs`),
//! and the request is rebuilt over the paths they lead to, which the gates
//! are asked of again, so a link never reaches more than its target path
//! would. A link at the last component of an op that acts on the link
//! itself is left there for its handler.

use alloc::string::String;
use alloc::vec::Vec;

use super::fs_gate::named;
use super::handlers::path::normalize;
use super::link_follow::{follow, MAX_HOPS};
use super::link_rules::{excl, follows_last, refuse_at_link};
use crate::protocol::{Request, EACCES, EEXIST, ELOOP, OP_OPEN, OP_RENAME, OP_STAT};
use crate::store::Store;

/// The payload of `req` over the paths its links lead to, None when it
/// names no link, or the errno that refuses it. `caller` is asked, as the
/// handlers ask it, only when the request names a path: a payload pid that
/// is not the sender is refused before any link is looked at. `gate` is
/// asked of each link passed through (gates.rs `hop`).
pub fn walk(
    store: &Store,
    req: &Request<'_>,
    caller: impl FnOnce() -> Result<u32, i32>,
    gate: impl Fn(&str) -> Option<i32>,
) -> Result<Option<Vec<u8>>, i32> {
    let rest = req.payload.get(4..).unwrap_or(&[]);
    let paths = named(req.op, rest);
    if paths.iter().all(Option::is_none) {
        return Ok(None);
    }
    let caller = caller()?;
    let link = |p: &str| store.link_at(p).map(|(target, maker, _)| (String::from(target), maker));
    let mut led = Vec::new();
    for raw in paths.iter().flatten() {
        // A path that does not normalize is its handler to refuse.
        let Some(path) = core::str::from_utf8(raw).ok().and_then(normalize) else {
            return Ok(None);
        };
        // The directories on the way first, so the rules of the last
        // component meet a link however it was reached.
        let mut hops = MAX_HOPS;
        let dir = follow(&path, false, caller, &mut hops, link, &gate)?;
        // What a link on the way led to is gated before anything about it is
        // told: no EEXIST or ELOOP comes back for a path the caller may not see.
        if dir != path {
            gate(&dir).map_or(Ok(()), Err)?;
        }
        let at_link = store.link_at(&dir).is_some();
        let last = follows_last(req.op, req.flags);
        if at_link && !last {
            refuse_at_link(req.op, req.flags)?;
        }
        if at_link && last && req.op == OP_OPEN && excl(rest) {
            return Err(EEXIST);
        }
        let to = if at_link && last {
            let to = follow(&dir, true, caller, &mut hops, link, &gate)?;
            gate(&to).map_or(Ok(()), Err)?;
            to
        } else {
            dir
        };
        // Only its maker moves or looks at a link, so no process can set
        // another one down where its maker will follow it.
        let foreign = match req.op {
            OP_RENAME => store.foreign_links(&to, |_, maker| maker == caller),
            OP_STAT => store.link_at(&to).is_some_and(|(_, maker, _)| maker != caller),
            _ => false,
        };
        if foreign {
            return Err(EACCES);
        }
        led.push(to);
    }
    let same = paths.iter().flatten().zip(&led).all(|(raw, to)| *raw == to.as_bytes());
    if same {
        return Ok(None);
    }
    let used: usize = paths.iter().flatten().map(|raw| 1 + raw.len()).sum();
    let mut payload = Vec::from(&req.payload[..4]);
    for to in &led {
        let Ok(len) = u8::try_from(to.len()) else { return Err(ELOOP) };
        payload.push(len);
        payload.extend_from_slice(to.as_bytes());
    }
    payload.extend_from_slice(&rest[used..]);
    Ok(Some(payload))
}
