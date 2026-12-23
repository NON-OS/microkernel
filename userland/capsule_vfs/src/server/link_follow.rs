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

//! A path with the links on its way replaced by their targets, for the
//! process that made them alone. Pure over the link lookup and the gate, so
//! the host proofs walk every case.

use alloc::string::String;
use alloc::vec::Vec;

use crate::protocol::{EACCES, ELOOP, ENAMETOOLONG};

/// The most links one path passes through, as Linux allows.
pub const MAX_HOPS: usize = 40;
/// The longest path a request may name, so the longest a link may give.
const MAX_PATH: usize = 255;

/// `path` (normalized, absolute) with every link on its way replaced by
/// its target, and the last component too when `last` says so. `link`
/// gives the target and maker of a link at a path. `gate` is asked of each
/// link path before it is read, and its refusal is the answer, so no error
/// here tells a caller anything about a path the gate keeps from it.
/// Another process's link answers EACCES; a link past the `hops` a whole
/// request may still pass ELOOP; a result past `MAX_PATH` ENAMETOOLONG.
pub fn follow(
    path: &str,
    last: bool,
    caller: u32,
    hops: &mut usize,
    link: impl Fn(&str) -> Option<(String, u32)>,
    gate: impl Fn(&str) -> Option<i32>,
) -> Result<String, i32> {
    let mut at = String::from(path);
    'walk: loop {
        let ends = at.match_indices('/').skip(1).map(|(i, _)| i).chain([at.len()]);
        for end in ends.collect::<Vec<_>>() {
            if end == at.len() && !last {
                break;
            }
            let Some((target, maker)) = link(&at[..end]) else { continue };
            if let Some(errno) = gate(&at[..end]) {
                return Err(errno);
            }
            if maker != caller {
                return Err(EACCES);
            }
            *hops = hops.checked_sub(1).ok_or(ELOOP)?;
            let base = if target.starts_with('/') { "" } else { parent(&at[..end]) };
            at = fold(&[base, "/", &target, &at[end..]].concat());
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
