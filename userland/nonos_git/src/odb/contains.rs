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
//! Whether the repository holds an object, without reading it.

extern crate alloc;

use alloc::format;

use crate::oid::ObjectId;
use crate::pack::pack_lookup_in;
use crate::storage::Storage;

use super::object_path::object_path;
use super::packs::{pack_names, StoredFile};

/// Whether `id` is here, loose or in a pack.
///
/// A pack is asked through its index only, so this costs one index read per
/// pack, not a read of the pack. It says the object is listed, not that its
/// bytes are sound: reading it is what checks that.
pub fn contains_object<S: Storage>(storage: &S, git_dir: &str, id: &ObjectId) -> bool {
    if storage.exists(&object_path(git_dir, id)) {
        return true;
    }
    pack_names(storage, git_dir).iter().any(|base| {
        let path = format!("{base}.idx");
        pack_lookup_in(&StoredFile { storage, path: &path }, id).is_some()
    })
}
