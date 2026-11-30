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
//! The ids every ref of a repository points at.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::oid::ObjectId;
use crate::storage::Storage;

/// How deep under `refs/` a ref may sit. `refs/remotes/origin/feature/x`
/// is four; git itself does not bound this, but a walk must.
const MAX_DEPTH: usize = 16;

/// How many ref ids are collected. More than a fetch sends as haves, so the
/// bound costs nothing a fetch uses.
const MAX_TIPS: usize = 4096;

/// The distinct ids of the loose refs under `refs/` and of `packed-refs`.
///
/// A symbolic ref (`ref: ...`) is skipped; what it names is listed under its
/// own path. A ref file that does not hold one hex id is skipped too: it is
/// not something to tell a server we have. The order is the walk's, sorted
/// directory by directory, so the same repository gives the same list.
pub fn ref_tips<S: Storage>(storage: &S, git_dir: &str) -> Vec<ObjectId> {
    let mut out = Vec::new();
    walk(storage, &format!("{git_dir}/refs"), 0, &mut out);
    if let Ok(packed) = storage.read(&format!("{git_dir}/packed-refs")) {
        for line in packed.split(|b| *b == b'\n') {
            // `#` is the header, `^` the peeled id of the tag above.
            if line.starts_with(b"#") || line.starts_with(b"^") || line.len() < 41 {
                continue;
            }
            if line[40] == b' ' {
                push(&mut out, &line[..40]);
            }
        }
    }
    out
}

fn walk<S: Storage>(storage: &S, dir: &str, depth: usize, out: &mut Vec<ObjectId>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(mut names) = storage.read_dir(dir) else {
        return;
    };
    names.sort();
    for name in names {
        if name.starts_with('.') || name.ends_with(".lock") {
            continue;
        }
        let path: String = format!("{dir}/{name}");
        if storage.is_dir(&path) {
            walk(storage, &path, depth + 1, out);
        } else if let Ok(body) = storage.read(&path) {
            let body = body.strip_suffix(b"\n").unwrap_or(&body);
            if body.len() == 40 {
                push(out, body);
            }
        }
    }
}

fn push(out: &mut Vec<ObjectId>, hex: &[u8]) {
    if out.len() == MAX_TIPS {
        return;
    }
    let Some(id) = core::str::from_utf8(hex).ok().and_then(ObjectId::from_hex) else {
        return;
    };
    if !out.contains(&id) {
        out.push(id);
    }
}
