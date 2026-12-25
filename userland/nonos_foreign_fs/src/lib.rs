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

//! The file systems of drives NONOS did not format, and the partition tables
//! that hold them, read through a sector source the caller supplies
//! (`Sectors`), and FAT, exFAT and ext4 written through one that also
//! writes (`SectorsMut`).
//!
//! Every byte a drive gives is untrusted: a field is checked before it sizes
//! a read, a chain is bounded by the clusters the volume has, and a value
//! that does not add up is an `FsError`, never a panic. Nothing here
//! touches a device or holds a capability, so the same code runs in a
//! capsule and in the host tests.

#![no_std]

extern crate alloc;

pub mod check;
mod dev;
mod dev_write;
mod error;
pub mod exfat;
pub mod ext4;
pub mod fat;
mod fold;
mod label;
mod le;
pub mod look;
pub mod ntfs;
pub mod part;

pub(crate) use dev::cached_bytes;
pub use dev::{read_at, Sectors, SECTOR};
pub use dev_write::{write_at, SectorsMut};
pub use error::FsError;
