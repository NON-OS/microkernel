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

//! The token a spawn carries to ask for the toolchain reader mark
//! (adr/0024). Its field is private and only `spawn_vfs_capsule`, in this
//! module, makes one, so no other spawn can ask for the mark; it is neither
//! `Clone` nor `Copy`, so one token marks one process.

/// Asks the install to write the toolchain reader mark for the pid it
/// spawns, before the pid first runs.
pub(crate) struct ToolchainReader(());

impl ToolchainReader {
    /// The token of the vfs spawn.
    pub(super) const fn vfs() -> Self {
        ToolchainReader(())
    }
}
