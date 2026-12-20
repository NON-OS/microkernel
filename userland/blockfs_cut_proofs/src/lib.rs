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

//! The data volume of the kernel cut by power, on the host.
//!
//! `fs::blockfs` is the shipping BlockFS tree and `fs::cryptoblock` the
//! shipping sector seal and held-sector run, both mounted with `#[path]`.
//! Only what touches the machine is a double: the device (`disk`), the
//! RAM volume, the lock and shootdown hooks of SMP, the RNG and the hash.
//! The device double records every request, so a test can rebuild the disk
//! as a power cut at any point would leave it. Not a model of the drivers:
//! what a driver does with a flush is its own proof.

extern crate alloc;

pub mod crypto;
pub mod disk;
pub mod fs;
pub mod hardware;
mod log;
mod services;
mod smp;

pub mod cut;
