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
//! or set where it reaches (rules.rs): the capability bits, the ceiling a
//! local build is held to, and the rules.

// The bits and the ceiling live here, beside the rule that admits under
// them, so the rule names nothing outside this file and extracts alone.

/// Capability bits, as abi/caps.toml numbers them.
pub const CORE_EXEC: u64 = 1 << 0;
pub const NETWORK: u64 = 1 << 2;
pub const IPC: u64 = 1 << 3;
pub const MEMORY: u64 = 1 << 4;
pub const FILE_SYSTEM: u64 = 1 << 6;
pub const DEBUG: u64 = 1 << 8;
pub const LOCAL_SIGN: u64 = 1 << 33;
pub const PROCESS_SPAWN: u64 = 1 << 44;

/// The most a program this machine built may hold: to run, to reach the
/// file service, to map memory, and to read and write files below its root.
/// No Network, Debug, ProcessSpawn, LocalSign or ForeignExec, no hardware,
/// graphics, admin or capture bit: a build script fetches nothing, starts
/// nothing and mints nothing.
pub const LOCAL_CEILING: u64 = CORE_EXEC | IPC | MEMORY | FILE_SYSTEM;

// The ceiling holds files and none of the scarce bits; a change that widens
// it fails the build here, not in a review.
const _: () = assert!(
    LOCAL_CEILING & FILE_SYSTEM != 0
        && LOCAL_CEILING & (NETWORK | DEBUG | LOCAL_SIGN | PROCESS_SPAWN) == 0
);

/// Why a local-build spawn was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The tag was not proved by the local-build root of this machine.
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
/// machine local-build root and no other.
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

/// Whether `caller` may read the file root of `target`, each given as its
/// thread group: the process itself, or the file service, which is the one
/// that enforces it (`file_service` is the group that holds its endpoint).
/// Nobody else learns where another process is held.
pub fn may_read_root(caller: u32, target: u32, file_service: Option<u32>) -> bool {
    caller != 0 && (caller == target || file_service == Some(caller))
}
