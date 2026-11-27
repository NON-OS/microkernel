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

//! Who may start a program this machine built, with what, and who may read
//! or set where it reaches (rules.rs).

use super::{LOCAL_CEILING, PROCESS_SPAWN};

/// Why a local-build spawn was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The tag was not proved by this machine's own local-build root.
    NotLocalBuild,
    /// The caller does not hold ProcessSpawn.
    NoProcessSpawn,
    /// A bit outside LOCAL_CEILING was asked for.
    BeyondCeiling,
    /// A bit the caller does not hold was asked for.
    BeyondCaller,
}

/// The caps a local-build child starts with, or why it may not start.
/// `local_build` says whether the attestation was proved under this
/// machine's local-build root and no other.
pub fn local_admit(local_build: bool, requested: u64, caller_caps: u64) -> Result<u64, Refusal> {
    if !local_build {
        return Err(Refusal::NotLocalBuild);
    }
    if caller_caps & PROCESS_SPAWN == 0 {
        return Err(Refusal::NoProcessSpawn);
    }
    if requested & !LOCAL_CEILING != 0 {
        return Err(Refusal::BeyondCeiling);
    }
    if requested & !caller_caps != 0 {
        return Err(Refusal::BeyondCaller);
    }
    Ok(requested)
}

/// Whether a request may run: an op that walks the whole store (a search,
/// usage, the journal) is refused to a caller held to a root.
pub fn op_allowed(rooted: bool, whole_store: bool) -> bool {
    !(rooted && whole_store)
}

/// Whether `caller` may read the file root of `target`, each given as its
/// thread group: the process itself, or the file service, which is the one
/// that enforces it (`file_service` is the group that holds its endpoint).
/// Nobody else learns where another process is held.
pub fn may_read_root(caller: u32, target: u32, file_service: Option<u32>) -> bool {
    caller != 0 && (caller == target || file_service == Some(caller))
}

/// Whether `caller` may set the file root of `target`, whose parent is
/// `parent_of_target`: the target itself or its parent, and never pid 0.
pub fn may_set_root(caller: u32, target: u32, parent_of_target: Option<u32>) -> bool {
    caller != 0 && (caller == target || parent_of_target == Some(caller))
}
