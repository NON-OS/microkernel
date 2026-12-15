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

//! The ask of every install once its child is in the process table, where
//! it counts as live, and before it can run: the place the bound of its
//! parent holds for it is held still (from_vfs/load/child_kept.rs). A place
//! the teardown of the spawning thread gave back meanwhile was counted by
//! no reserve since, and the child would start one past the bound: it is
//! refused as a kill (the spawning thread is one) and torn down unrun.

use super::super::super::spec::SpawnError;
use super::super::super::AttestedParent;

/// Refuse, `Killed`, the child of a place given back; one of a parent with
/// no place goes on.
pub(super) fn kept(parent: impl Into<Option<AttestedParent>>) -> Result<(), SpawnError> {
    if parent.into().is_none_or(AttestedParent::kept) {
        Ok(())
    } else {
        Err(SpawnError::Killed)
    }
}
