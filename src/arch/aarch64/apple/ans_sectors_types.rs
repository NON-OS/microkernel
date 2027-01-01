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

//! What a read of the SSD in sectors (ans_sectors.rs) is made of, and how it
//! can end.

use super::ans_buffer::{PAGE, TRANSFER_MAX};
use super::ans_queue::SendError;
use super::ans_read::Beyond;
use super::ans_start_types::Why;

pub const SECTOR: usize = 512;
pub(super) const PER_BLOCK: u64 = PAGE / SECTOR as u64;
/// Reads out at once, each of at most TRANSFER_MAX bytes.
pub const SLOTS: usize = 8;
pub const MEMORY_BYTES: u64 = SLOTS as u64 * TRANSFER_MAX;
/// How long one read may take.
pub const READ_MS: u64 = 5000;
pub(super) static ZEROS: [u8; TRANSFER_MAX as usize] = [0; TRANSFER_MAX as usize];

/// A read that is out: its tag, where the bytes asked for will be, and where
/// in the answer they belong.
pub(super) struct Part {
    pub tag: u8,
    pub from: u64,
    pub at: usize,
    pub len: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    Down(Why),
    /// No memory for the reads.
    NoMemory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// Not a number of whole sectors, or none.
    Length,
    /// Past the end of the SSD.
    Beyond,
    /// The SSD answered with this status.
    Media(u16),
    /// The clock stood still over a read, so it was taken down.
    Stalled,
    /// The controller is down, and why.
    Down(Why),
}

impl From<Beyond> for SendError {
    fn from(why: Beyond) -> Self {
        SendError::Refused(why)
    }
}
