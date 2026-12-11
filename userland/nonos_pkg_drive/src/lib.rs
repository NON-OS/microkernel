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

//! A read-only package drive: a toolchain, or a set of model files, laid on
//! a drive of its own and read in pieces. Nothing is trusted until checked:
//!
//! ```text
//!   byte 0         the header, 4096 bytes: geometry, roots, signatures
//!   table_off      the entry table: every path, sorted, with its bytes' place
//!   groups_off     the group list: one BLAKE3 per group of 2048 chunks
//!   digests_off    the chunk digests, one 64 KiB group after another
//!   data_off       the data, in 64 KiB chunks
//! ```
//!
//! The header signed part names the entry table BLAKE3 and the group
//! those of list. The group list names each group of chunk digests, and each chunk
//! digest names its chunk. A reader checks the table and the group list once,
//! a group of digests when it first needs one, and every chunk before a byte
//! of it leaves the reader. A 42 GB model holds 10 KiB of group digests in
//! memory, and 64 KiB more for each group it reads from.
//!
//! The signatures over the header are laid out here and checked by the
//! the reader of drive against the trust anchor (`sig`, a default feature). A
//! reader handed a header someone else checked, as the walk of the kernel over the
//! header it kept at boot is, builds without it and links no signature code.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod digest;
pub mod entry;
pub mod error;
pub mod groups;
pub mod header;
mod header_geometry;
pub mod layout;
pub mod mount;
pub mod proof;
mod le;
pub mod reader;
#[cfg(feature = "sig")]
pub mod sig;
pub mod table;
pub mod table_check;
pub mod table_find;

#[cfg(feature = "pack")]
pub mod pack;

#[cfg(feature = "testing")]
pub mod testing;

pub use entry::{Entry, Kind};
pub use error::Error;
pub use groups::Groups;
pub use header::{Header, Role};
pub use table::Table;
