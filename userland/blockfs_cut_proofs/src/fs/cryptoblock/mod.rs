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

//! Cryptoblock as the kernel builds it, file by file, but for three: the
//! device sends to the disk double (`device.rs`), the RAM volume is never on
//! (`ram.rs`), and the volume I/O scope admits every caller (`volume_io.rs`).
//! The seal, the open, the held run and its drain, the window and the epoch
//! are the shipping files, so the order in which sectors and flushes reach
//! the disk is the order the kernel sends them in.

#[path = "../../../../../src/fs/cryptoblock/constants.rs"]
mod constants;
mod device;
#[path = "../../../../../src/fs/cryptoblock/epoch.rs"]
mod epoch;
#[path = "../../../../../src/fs/cryptoblock/error.rs"]
mod error;
#[path = "../../../../../src/fs/cryptoblock/map_block.rs"]
mod map_block;
#[path = "../../../../../src/fs/cryptoblock/open.rs"]
mod open;
#[path = "../../../../../src/fs/cryptoblock/pending.rs"]
mod pending;
#[path = "../../../../../src/fs/cryptoblock/pending_rule.rs"]
mod pending_rule;
#[path = "../../../../../src/fs/cryptoblock/pending_send.rs"]
mod pending_send;
pub mod ram;
#[path = "../../../../../src/fs/cryptoblock/read.rs"]
mod read;
#[path = "../../../../../src/fs/cryptoblock/read_ahead.rs"]
mod read_ahead;
#[path = "../../../../../src/fs/cryptoblock/seal.rs"]
mod seal;
#[path = "../../../../../src/fs/cryptoblock/sector_open.rs"]
mod sector_open;
mod volume_io;
#[path = "../../../../../src/fs/cryptoblock/window.rs"]
mod window;
#[path = "../../../../../src/fs/cryptoblock/write.rs"]
mod write;
#[path = "../../../../../src/fs/cryptoblock/write_deferred.rs"]
mod write_deferred;

pub use constants::{PLAIN_BLOCK_BYTES, SECTOR_BYTES};
pub use epoch::epoch;
pub use error::CryptoBlockError;
pub use open::{open, open_into};
pub use read::read;
pub use read_ahead::ReadAhead;
pub use seal::seal;
pub(in crate::fs) use volume_io::volume_scope;
pub use window::{set_window, window_sectors};
pub use write::write;
pub use write_deferred::{drop_held, flush_held, write_deferred};
