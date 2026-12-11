// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Cryptoblock, the sealed sector layer under BlockFS: declares the seal,
//! open, pending-send, read-ahead, window and RAM modules and re-exports
//! `read`, `write`, `write_deferred`, `seal`, `open` and the window controls.

mod constants;
mod device;
mod epoch;
mod error;
mod map_block;
mod open;
mod pending;
mod pending_rule;
mod pending_send;
pub mod ram;
mod read;
mod read_ahead;
mod seal;
mod sector_open;
mod volume_io;
mod window;
mod write;
mod write_deferred;

pub use constants::{PLAIN_BLOCK_BYTES, SECTOR_BYTES};
pub use epoch::epoch;
pub use error::CryptoBlockError;
pub use open::{open, open_into};
pub use read::read;
pub use read_ahead::ReadAhead;
pub use seal::seal;
pub(in crate::fs) use volume_io::volume_scope;
pub use volume_io::VolumeIo;
pub use window::{set_window, window_sectors};
pub use write::write;
pub use write_deferred::{drop_held, flush_held, write_deferred};
