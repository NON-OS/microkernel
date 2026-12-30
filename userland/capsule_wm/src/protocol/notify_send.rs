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

//! What a failed lifecycle notification means for its subscriber.
//!
//! Any failed send dropped the subscriber for good. The desktop shell is the
//! subscriber that matters, and its inbox takes every pointer motion the
//! input router mirrors to it, so a burst of motion as a window opened could
//! fill it: the kernel answers EBUSY, the shell lost its subscription, and it
//! never subscribes again once it has. From then on the dock never marked an
//! app opened or closed. A full inbox now keeps the event waiting for that
//! receiver, offered again on later turns (pending_notices.rs), never in a
//! loop of yields that held up every other request; only an inbox that is
//! gone or refused drops the subscriber.

/// The kernel's EBUSY: the receiver's inbox is full.
pub const EBUSY: i64 = -16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// Delivered.
    Done,
    /// The inbox is full: the notice waits, offered again later.
    Again,
    /// The inbox is gone or refuses this sender: drop the subscriber.
    Gone,
}

pub fn sent(rc: i64) -> Sent {
    match rc {
        0.. => Sent::Done,
        EBUSY => Sent::Again,
        _ => Sent::Gone,
    }
}
