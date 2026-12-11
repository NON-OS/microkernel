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

//! One conversation with a proxy, as state, with no call in it.
//!
//! A send never waits on the answer of the proxy: while net.socks5 opens a cold
//! mixnet connection (up to four net.nym calls of 15 s each) that wait reaches
//! 75 s on the thread that draws the window, and the browser looks hung.
//! Nothing waits longer than the poll wait. Bytes handed to `take` go out
//! in numbered frames; a frame that has not been answered stays `asked`,
//! number and bytes alike, and the next exchange asks it again unchanged.
//! The proxy keeps its answer to a number and gives it back for the same
//! bytes, so they reach the exit once however many times they are asked.
//!
//! While a frame is asked, nothing else is: not new bytes, which would go
//! under a number the proxy has not finished with, and not an empty poll,
//! which under that number would be read as the next exchange if the asked
//! frame never reached the proxy (a call the kernel turned away as busy), and
//! the bytes in it would be skipped. A read therefore asks the asked frame.
//!
//! Pure, so the proofs drive it against a proxy that answers late or never.

use alloc::vec::Vec;

mod exchange;
mod state;

/// Bytes a conversation holds that have not gone in a frame yet. The
/// request of a page is a few KiB and a TLS flight less; past this the
/// caller is writing without reading, and refusing is better than holding
/// more.
pub const UNSENT_MAX: usize = 256 * 1024;

/// The frame asked and not yet answered.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Asked {
    /// The reset every conversation begins with.
    Reset,
    /// Stream bytes, under their number.
    Bytes { seq: u32, bytes: Vec<u8> },
}

/// Why bytes were not taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The far end finished, or the proxy can no longer be asked.
    Finished,
    /// More is waiting to go than a conversation holds.
    Full,
}

/// Why the proxy can be asked nothing more, when that is not the far end
/// finishing: each is said to the reader for what it is, rather than all
/// of them reading as the exit closing the connection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Broke {
    /// A call was refused outright: no proxy at the port any more.
    Gone,
    /// It answered with bytes that are not an answer, or too many of them.
    Garbled,
    /// It said it holds no such conversation: it was restarted under it.
    Lost,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Conv {
    /// The stream every frame of this conversation names; 0 names none.
    stream: u32,
    /// The number of the next exchange. It moves on only when one is
    /// answered.
    seq: u32,
    /// Bytes the proxy has answered that the reader has not taken yet.
    pending: Vec<u8>,
    /// The proxy said the far end finished: nothing more will come.
    closed: bool,
    /// A call to the proxy was refused, or it answered with something that
    /// is not an answer: nothing more will come either.
    broken: bool,
    /// Why, once `broken`.
    why: Option<Broke>,
    /// Bytes taken and not yet put in a frame.
    unsent: Vec<u8>,
    asked: Option<Asked>,
}
