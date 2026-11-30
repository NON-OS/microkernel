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

use super::types::{Store, MAX_FILES};

impl Store {
    // Store occupancy: current entry count, total bytes held, and the entry
    // ceiling, so a caller can show how full the filesystem is.
    //
    // Known residual (NKA-2026-049): this walks every node, the guarded
    // trees included, as capacity must. So usage minus the visible dirstat of
    // "/" gives the number and total size of the Linux personality's private
    // files to any FileSystem holder, though never their names or content.
    // Leaving them out here would make free space wrong for every capsule.
    // The structural fix is a separate store for the guarded trees, with a
    // capacity drawn from the volume once; until then
    // `usage_still_counts_the_guarded_trees` in fs_proofs pins this.
    pub fn usage(&self) -> (u32, u64, u32) {
        let bytes = self.files.iter().map(|f| f.data.len() as u64).sum();
        (self.files.len() as u32, bytes, MAX_FILES as u32)
    }
}
