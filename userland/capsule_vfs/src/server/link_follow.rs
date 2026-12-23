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

//! A path with the links on its way replaced by where they lead, for a
//! caller that may use each (the use page): a stamped link under exactly
//! its stamp, read so that it never leaves it; an unstamped one by its
//! unrooted maker alone. Pure over the link lookup, the one root of the
//! request and the gate, so the host proofs walk every case.

use alloc::string::String;
use alloc::vec::Vec;

use crate::protocol::{EACCES, ELOOP, ENAMETOOLONG};
use crate::store::{OneRoot, Stamp};

/// The most links one request passes through, as Linux allows one path.
pub const MAX_HOPS: usize = 40;
/// The longest path a request may name, so the longest a link may give.
const MAX_PATH: usize = 255;

/// What `link` gives of a link: its target, maker and stamp.
pub type Seen = (String, u32, Option<Stamp>);

/// `path` (normalized, absolute) with every link on its way replaced by
/// where it leads, and the last component too when `last` says so. `link`
/// gives the link at a path; `root` is the one root of the request and
/// `caller` the process it acts for. `gate` is asked of each link path
/// before it is read, and its refusal is the answer, so no error here
/// tells a caller anything about a path the gate keeps from it. A link the
/// caller may not use, or a stamped reading that leaves its stamp, answers
/// EACCES; a link past the `hops` the whole request may still pass ELOOP;
/// a path past `MAX_PATH` after any hop ENAMETOOLONG.
pub fn follow(
    path: &str,
    last: bool,
    caller: u32,
    root: &OneRoot<'_>,
    hops: &mut usize,
    link: impl Fn(&str) -> Option<Seen>,
    gate: impl Fn(&str) -> Option<i32>,
) -> Result<String, i32> {
    let mut at = String::from(path);
    'walk: loop {
        let ends = at.match_indices('/').skip(1).map(|(i, _)| i).chain([at.len()]);
        for end in ends.collect::<Vec<_>>() {
            if end == at.len() && !last {
                break;
            }
            let (name, rest) = at.split_at(end);
            let Some((target, maker, stamp)) = link(name) else { continue };
            if let Some(errno) = gate(name) {
                return Err(errno);
            }
            if !root.get().may_use(stamp.as_ref(), maker, caller) {
                return Err(EACCES);
            }
            *hops = hops.checked_sub(1).ok_or(ELOOP)?;
            let led = match &stamp {
                Some(stamp) => {
                    fold(&[stamp.lead(name, &target).ok_or(EACCES)?.as_str(), rest].concat())
                }
                None => {
                    let base = if target.starts_with('/') { "" } else { parent(name) };
                    fold(&[base, "/", &target, rest].concat())
                }
            };
            // Held at each hop, so no path a walk holds passes the bound
            // and its cost stays what the use page states.
            if led.len() > MAX_PATH {
                return Err(ENAMETOOLONG);
            }
            at = led;
            continue 'walk;
        }
        return if at.len() > MAX_PATH { Err(ENAMETOOLONG) } else { Ok(at) };
    }
}

/// The directory `path` is in: `/tmp` for `/tmp/l`, empty for `/l`.
fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

/// `path` with empty and `.` components dropped and each `..` taking the
/// component before it, never above `/`: how a target text is read.
pub fn fold(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    if parts.is_empty() {
        return String::from("/");
    }
    parts.iter().flat_map(|p| ["/", p]).collect()
}
