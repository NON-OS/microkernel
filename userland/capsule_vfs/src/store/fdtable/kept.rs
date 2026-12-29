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

//! Which children of a folder a power off brings back, set beside what is
//! in memory: the disk's records by name and digest, against the files.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_disk_map::digest16;

use super::query::PRIVATE;
use super::types::Store;

/// How a child the disk holds a record of stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The record holds the bytes in memory.
    Same,
    /// The record holds other bytes: a power off brings those back.
    Older,
}

impl Kept {
    /// The byte the wire carries for it.
    pub fn byte(self) -> u8 {
        match self {
            Kept::Same => 1,
            Kept::Older => 2,
        }
    }
}

impl Store {
    /// The direct children of `dir` that `records` name and that `viewer`
    /// sees in a listing of `dir`, in record order: a record whose file is
    /// not in memory, or is a private file of another, is left out, so this
    /// names nothing a listing would not.
    pub fn kept_children(
        &self,
        dir: &str,
        viewer: u32,
        records: &[(String, [u8; 16])],
    ) -> Vec<(String, Kept)> {
        let base = dir.trim_end_matches('/');
        let mut out = Vec::new();
        for (name, digest) in records {
            let Some(rest) = name.strip_prefix(base).and_then(|r| r.strip_prefix('/')) else {
                continue;
            };
            if rest.is_empty() || rest.contains('/') {
                continue;
            }
            let Some(at) = self.find(name) else {
                continue;
            };
            let file = &self.files[at];
            if file.is_dir || (file.name.starts_with(PRIVATE) && file.owner != viewer) {
                continue;
            }
            /* A streamed file is the record itself; nothing of it is in memory. */
            let same = file.streamed.is_some() || digest16(&file.data) == *digest;
            out.push((String::from(rest), if same { Kept::Same } else { Kept::Older }));
        }
        out
    }
}
