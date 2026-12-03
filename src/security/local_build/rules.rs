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

//! The rules of the local-build tier: who may start a program this machine
//! built, with what, and which files it may reach. Pure, and naming nothing
//! outside these files, so each rule is proved about the code that runs
//! (kernel_proofs tests every case on the host; verification extracts it).
//!
//! A program cargo has just linked carries no vendor certificate and no
//! signed manifest. Its parent, holding LocalSign, tags it with this
//! machine's key (security::local_build::sign); MkProcSpawn admits the tag
//! in their place, inside `LOCAL_CEILING` and inside the parent's own caps.
//! The child reaches the file service alone (its peer list), and only below
//! the file root its parent gave it.

#[path = "rules_admit.rs"]
mod admit;
#[path = "rules_path.rs"]
mod path;

pub use admit::{local_admit, may_read_root, Refusal};
pub use path::{inside_root, narrow_root, normalize};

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
