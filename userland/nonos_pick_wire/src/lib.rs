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

//! One file the person picks in Files for the program that asked, by the
//! frames in this crate. A program asks Files to open a file for it (up to a
//! size) or to save one (a suggested name and its size); Files shows who
//! asks, by the name the kernel holds for the sender, and the person picks
//! or refuses there. The bytes then go in chunks over IPC to or from that
//! one process alone, which learns the file's plain name and size, never
//! where it is.
//!
//! Every frame is a 12-byte header and a body:
//!
//! `magic "NPK1" | op u8 | status u8 | 0 u16 | len u32 LE | body[len]`
//!
//! A request has status 0; a reply carries the request's op and its status,
//! and a body only when the status is `OK`.
//!
//! | op | request body | reply body |
//! |---|---|---|
//! | `ASK_OPEN` 1 | `max u64` | empty |
//! | `ASK_SAVE` 2 | `total u64 \| name_len u8 \| name` | empty |
//! | `STATE` 3 | empty | `state u8`, then when chosen `size u64 \| name_len u8 \| name` |
//! | `READ` 4 | `offset u64 \| max u32` | up to `max` bytes from `offset` |
//! | `WRITE` 5 | `offset u64 \| chunk` | `written u64` |
//! | `END` 6 | empty | empty |
//!
//! A read or a write starts where the last one ended. A pick ends with its
//! last byte, on `END`, when the person refuses, when either program ends,
//! or after `IDLE_MS` without a call from the asker (desk.rs).

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod body;
mod desk;
mod frame;
mod name;

pub use body::*;
pub use desk::*;
pub use frame::*;
pub use name::*;

pub const PICK_MAGIC: [u8; 4] = *b"NPK1";
pub const PICK_HEADER: usize = 12;
/// The most a body carries.
pub const PICK_MAX_BODY: usize = 32 * 1024;
/// The most bytes one chunk carries: a write's body less its offset.
pub const CHUNK_MAX: usize = PICK_MAX_BODY - 8;
/// The longest plain name, in bytes.
pub const NAME_MAX: usize = 96;
/// How long a pick lasts without a call from the program that asked.
pub const IDLE_MS: u64 = 30_000;

pub const ASK_OPEN: u8 = 1;
pub const ASK_SAVE: u8 = 2;
pub const STATE: u8 = 3;
pub const READ: u8 = 4;
pub const WRITE: u8 = 5;
pub const END: u8 = 6;
/// Files is asked to keep, at the person's word, a file the asker saved.
pub const ASK_KEEP: u8 = 7;
/// Whether `frame` asks the person for something, which only the window in
/// front may do: Files looks up who is in front for these ops alone.
pub fn is_ask(frame: &[u8]) -> bool {
    matches!(frame.get(4), Some(&(ASK_OPEN | ASK_SAVE | ASK_KEEP)))
}

/// The last op a frame may carry.
pub const LAST_OP: u8 = ASK_KEEP;

/// `STATE`'s reply: the person has not chosen yet, or has.
pub const WAITING: u8 = 0;
pub const CHOSEN: u8 = 1;
/// The state of a keep ask the person said yes to and Files kept.
pub const KEPT: u8 = 2;

pub const P_OK: u8 = 0;
pub const E_LEN: u8 = 1;
pub const E_BUSY: u8 = 2;
pub const E_NOPICK: u8 = 3;
pub const E_UNSEEN: u8 = 4;
pub const E_REFUSED: u8 = 5;
pub const E_ORDER: u8 = 6;
pub const E_SIZE: u8 = 7;
pub const E_NAME: u8 = 8;
pub const E_IO: u8 = 9;
pub const E_NOT_YET: u8 = 10;
pub const E_FULL: u8 = 11;
pub const E_SHUT: u8 = 12;

/// The words a program may show for a status; never a name or a path.
pub fn says(status: u8) -> &'static str {
    match status {
        P_OK => "done",
        E_LEN => "the request did not read",
        E_BUSY => "Files is already picking a file",
        E_NOPICK => "no file is being picked for this program",
        E_UNSEEN => "only the window in front may ask Files for a file",
        E_REFUSED => "no file was picked",
        E_ORDER => "the file's pieces came out of order",
        E_SIZE => "the file is not the size it was said to be",
        E_NAME => "not a plain file name",
        E_IO => "Files could not read or write the file",
        E_NOT_YET => "no file is picked yet",
        E_FULL => {
            "the room for kept files is full: the file was not kept, and a copy kept before is as it was"
        }
        E_SHUT => "this computer was started so that nothing is kept after power off",
        _ => "refused",
    }
}

#[cfg(test)]
mod tests;
