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
//! machine key (security::local_build::sign); MkProcSpawn admits the tag
//! in their place, inside `LOCAL_CEILING` and inside the caps of the parent.
//! The child reaches the file service alone (its peer list), and only below
//! the file root its parent gave it.
//!
//! A release built on another machine starts the same way, held to the
//! caps its enrolled release root pins (rules_release.rs).

#[path = "rules_admit.rs"]
mod admit;
#[path = "rules_path.rs"]
mod path;
#[path = "rules_release.rs"]
mod release;

pub use admit::{local_admit, may_read_root, Refusal};
pub use admit::{
    CORE_EXEC, DEBUG, FILE_SYSTEM, IPC, LOCAL_CEILING, LOCAL_SIGN, MEMORY, NETWORK, PROCESS_SPAWN,
};
pub use path::{inside_root, narrow_root, normalize};
pub use release::release_admit;
