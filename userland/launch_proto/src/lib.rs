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

//! The wire format of the desktop shell's launch requests, for both ends.
//!
//! Both ride the shell's NDSH frame (capsule_desktop_shell protocol/): the
//! bodies here are what follows its header, and a reply's body is what
//! follows its status word.
//!
//! - `OP_LAUNCH_LIST`: the request body is empty, or the generation the asker
//!   holds (u32). The reply is the generation now (u32, never 0), a count
//!   (u16) and that many entries, each a kind, an open flag, a length and a
//!   label; or, when the asker's generation is still the shell's, that
//!   generation and the count `UNCHANGED` with no entries.
//! - `OP_LAUNCH`: the request body is one label exactly as the list gave it.
//!   The reply is a status, a length and the shell's own words.
//!
//! Every reader is strict: a count that does not match the entries, a length
//! past the end, a kind or status out of range, or a byte left over is an
//! error, never a shorter or truncated answer.

#![no_std]

mod entries;
mod kind;
mod launch;
mod limits;
mod list_reply;
mod list_request;
mod list_write;
mod ops;
mod read;
mod status;

pub use entries::Entries;
pub use kind::{Entry, Kind};
pub use launch::{read_launch_reply, read_launch_request, write_launch_reply};
pub use limits::{ENTRIES_MAX, LABEL_MAX, LAUNCH_REPLY_MAX, LIST_REPLY_MAX, WORDS_MAX};
pub use list_reply::{read_list_reply, ListReply};
pub use list_request::{next_generation, read_list_request, write_unchanged, UNCHANGED};
pub use list_write::ListWriter;
pub use ops::{OP_LAUNCH, OP_LAUNCH_LIST};
pub use read::WireError;
pub use status::Status;

#[cfg(test)]
mod tests;
