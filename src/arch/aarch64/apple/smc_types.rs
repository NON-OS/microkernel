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

//! The SMC protocol fields, commands and answers (smc.rs).

pub const ENDPOINT: u8 = 0x20;
pub const SHMEM_SIZE: u64 = 0x1000;
/// The page macOS maps of the region on the M5 (26.7.3, 25G342).
pub const SHARED_PAGE: u64 = 0x4000;
/// What GET_KEY_INFO leaves in the shared buffer.
pub const INFO_LEN: usize = 6;
/// The most bytes an answer carries itself, with no shared buffer.
pub const INLINE_MAX: usize = 4;
/// The most bytes one key read or write carries.
pub const SIZE_MAX: usize = 255;
pub const MSG_READ_KEY: u8 = 0x10;
pub const MSG_WRITE_KEY: u8 = 0x11;
pub const MSG_GET_KEY_INFO: u8 = 0x13;
pub const MSG_INITIALIZE: u8 = 0x17;
pub const MSG_NOTIFICATION: u8 = 0x18;
pub const MSG_RW_KEY: u8 = 0x20;

/// The four characters of a key as the SMC names it, first character highest.
pub const fn key(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

pub const fn encode(cmd: u8, id: u8, size: u8, wsize: u8, data: u32) -> u64 {
    cmd as u64
        | ((id as u64 & 0xf) << 12)
        | ((size as u64) << 16)
        | ((wsize as u64) << 24)
        | ((data as u64) << 32)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmcError {
    /// INITIALIZE answered with a buffer not wholly in the SRAM window.
    Shmem(u64),
    NotReady,
    /// A command is already out.
    Busy,
    Size,
    /// The command passes through the shared buffer, and there is none.
    NoBuffer,
    /// A command that is no read, to an SMC that is only read.
    ReadOnly,
    /// No answer came in time.
    TimedOut,
    /// The SMC refused, with this result.
    Refused(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inbound {
    /// The shared buffer offset in the SRAM window, once initialized.
    Ready {
        shmem_offset: u64,
    },
    /// Initialized, with the shared buffer at an address no window is known for.
    Unplaced,
    /// The answer of the outstanding command: its size and the data word.
    Answer {
        size: u8,
        data: u32,
    },
    Notification(u32),
    /// A message no command is waiting for, or of another id.
    Stray,
}
