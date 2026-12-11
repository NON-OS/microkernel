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
//! The receipt checker of abi/receipt_chain.md §4, offline: each link
//! step passes or fails with the link and the field, the first failure ends
//! the check and every later step is marked not reached, and what a step
//! could not check without the bundle attachments or the Lean toolchain
//! is said in its notes. `nonos-verify <receipt>` and the Agora install
//! gate run it; it is no_std so the same check runs on NØNOS.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod check;
mod gate;
mod hashes;
mod report;
mod steps;
mod strict;
mod why;

pub use check::check;
pub use gate::{admit, Admitted, Refused};
pub use hashes::{seal_root, tree_hash, SEAL_DOMAIN, TREE_DOMAIN};
pub use report::{Note, Report, Status, Step};
pub use strict::Mode;
pub use why::Why;
