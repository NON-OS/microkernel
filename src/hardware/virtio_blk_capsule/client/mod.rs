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

//! The kernel client of each virtio-blk instance: capacity, flush,
//! healthcheck, block read and write, the disk serial, and `leave_leg`,
//! over a shared request sequence and status map, and a transport per
//! instance.

mod capacity;
mod flush;
mod healthcheck;
mod leave;
mod read_blocks;
mod seq;
mod serial;
mod status_map;
mod transport;
mod write_blocks;

pub use capacity::capacity;
pub use flush::flush;
pub use healthcheck::healthcheck;
pub(crate) use leave::leave_leg;
pub use read_blocks::read_blocks;
pub use serial::serial;
pub(in crate::hardware) use write_blocks::write_blocks;
