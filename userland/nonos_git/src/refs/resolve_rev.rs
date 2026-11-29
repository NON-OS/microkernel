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
//! Naming a commit: `HEAD`, a full id, or a ref.

extern crate alloc;

use alloc::format;

use crate::odb::contains_object;
use crate::oid::ObjectId;
use crate::storage::Storage;

use super::name::is_valid_ref_name;
use super::resolve_head::resolve_head;

/// The id `name` names: `HEAD`; a full 40-hex id that is here; or a ref,
/// tried as git tries them (`refs/<name>`, `refs/tags/`, `refs/heads/`,
/// `refs/remotes/`), loose first, then in `packed-refs`. Abbreviated ids
/// and revision syntax (`~`, `^`, `@{}`) are not read.
pub fn resolve_rev<S: Storage>(storage: &S, git_dir: &str, name: &str) -> Option<ObjectId> {
    if name == "HEAD" {
        return resolve_head(storage, git_dir);
    }
    if name.len() == 40 {
        if let Some(id) = ObjectId::from_hex(name) {
            return contains_object(storage, git_dir, &id).then_some(id);
        }
    }
    if !is_valid_ref_name(name) {
        return None;
    }
    let packed = storage.read(&format!("{git_dir}/packed-refs")).ok();
    for full in [
        format!("refs/{name}"),
        format!("refs/tags/{name}"),
        format!("refs/heads/{name}"),
        format!("refs/remotes/{name}"),
    ] {
        if let Ok(body) = storage.read(&format!("{git_dir}/{full}")) {
            let hex = body.strip_suffix(b"\n").unwrap_or(&body);
            if let Some(id) = core::str::from_utf8(hex).ok().and_then(ObjectId::from_hex) {
                return Some(id);
            }
        }
        if let Some(packed) = &packed {
            for line in packed.split(|b| *b == b'\n') {
                if line.len() > 41 && line[40] == b' ' && &line[41..] == full.as_bytes() {
                    return core::str::from_utf8(&line[..40]).ok().and_then(ObjectId::from_hex);
                }
            }
        }
    }
    None
}
