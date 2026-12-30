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

//! The box wire: the paired window's calls on the Linux personality's run
//! role (`app.linux.run`) for the core's files and for keeping the chats.
//! They share the run role's inbox with the SERVE_ONE frames and differ
//! from them by magic. A frame is a 12-byte header and a body:
//!
//! `magic "NBX1" | op u8 | status u8 | 0 u16 | len u32 LE | body[len]`
//!
//! A request has status 0; a reply carries the request's op, its status,
//! and a body only when the status is `OK`.
//!
//! | op | request body | reply body |
//! |---|---|---|
//! | `FILE_PUT` 1 | `offset u64 | total u64 | name_len u8 | name | chunk` | the box path when the file is whole, else empty |
//! | `FILE_GET` 2 | `offset u64 | max u32 | name_len u8 | name` | `total u64` then up to `max` bytes from `offset` |
//! | `FILE_ROOM` 3 | empty | `used u64 | quota u64` |
//! | `FILE_DROP` 4 | `name_len u8 | name` | empty |
//! | `KEEP` 5 | `what u8`: 0 state, 1 keep, 2 forget | `kept u8 | saved u8` |
//!
//! A put begins at offset 0, which makes the file and checks `total`
//! against the room; each later chunk starts where the bytes written end,
//! with the same `total`. All numbers are little-endian.

mod body;
mod frame;

pub use body::*;
pub use frame::*;

pub const BOX_MAGIC: [u8; 4] = *b"NBX1";
pub const BOX_HEADER: usize = 12;
/// The most a body carries.
pub const BOX_MAX_BODY: usize = 64 * 1024;
/// The most bytes one FILE_GET answers: the body less its `total`.
pub const GET_MAX: usize = BOX_MAX_BODY - 8;
pub const NAME_MAX: usize = 96;
/// Where the core finds a file the window placed.
pub const FILES_DIR: &str = "/root/files";

pub const FILE_PUT: u8 = 1;
pub const FILE_GET: u8 = 2;
pub const FILE_ROOM: u8 = 3;
pub const FILE_DROP: u8 = 4;
pub const KEEP: u8 = 5;

pub const KEEP_STATE: u8 = 0;
pub const KEEP_ON: u8 = 1;
pub const KEEP_FORGET: u8 = 2;
/// The window closes: a kept home whole on the disk now, as before a lock.
pub const KEEP_SAVE: u8 = 3;

/// `KEEP`'s reply: whether the chats are kept, and how the last save went.
pub const KEPT_LIVE: u8 = 0;
pub const KEPT_KEPT: u8 = 1;
pub const SAVED_NOT_YET: u8 = 0;
pub const SAVED_DONE: u8 = 1;
pub const SAVED_UNFINISHED: u8 = 2;
/// Saved, and the home is near the room a kept home has: what it writes
/// past that room is refused.
pub const SAVED_NEAR_FULL: u8 = 3;

pub const B_OK: u8 = 0;
pub const E_NAME: u8 = 1;
pub const E_EXIST: u8 = 2;
pub const E_FULL: u8 = 3;
pub const E_NOENT: u8 = 4;
pub const E_NOHOME: u8 = 5;
pub const E_ACCES: u8 = 6;
pub const E_LEN: u8 = 7;
pub const E_SEQ: u8 = 8;
pub const E_IO: u8 = 9;
pub const E_BUSY: u8 = 10;

/// The words a window may show for a status; never a name or content.
pub fn says(status: u8) -> &'static str {
    match status {
        B_OK => "done",
        E_NAME => "not a file name it can keep",
        E_EXIST => "a file of that name is there",
        E_FULL => "no room left for files",
        E_NOENT => "the file is not there",
        E_NOHOME => "the chat's home is not open",
        E_ACCES => "only the chat's own window may ask",
        E_LEN => "the request did not read",
        E_SEQ => "the file arrived out of order",
        E_IO => "the file could not be stored",
        E_BUSY => "busy saving; ask again",
        _ => "refused",
    }
}
