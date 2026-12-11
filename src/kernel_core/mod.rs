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

//! The kernel core: capsule pieces and blobs, boot init, process and
//! capsule spawning, and the surface registry; exports the microkernel
//! init and main entry points.

#[cfg(feature = "nonos-capsule-blobs")]
pub mod capsule_blobs;
pub mod capsule_piece;
pub mod init;
pub mod process_spawn;
pub mod surface_registry;

pub use init::{microkernel_init, microkernel_main};
