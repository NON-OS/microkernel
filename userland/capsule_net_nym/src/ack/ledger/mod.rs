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

//! The fragments sent and not yet acknowledged.
//!
//! The mixnet loses packets. A message is split across many of them, and the
//! far end rebuilds it only when every one has arrived: a request to an exit
//! carries its reply blocks with it and runs to a dozen packets or more, so a
//! loss of a few percent at each hop leaves most requests short of one
//! fragment. The exit then holds a message it can never finish and answers
//! nothing, which from here reads exactly like an exit that is not there.
//!
//! The reference client keeps every fragment until its acknowledgement comes
//! home and sends it again, on a fresh route, when it does not. This is that
//! record. It holds the fragment as plaintext, never the packet: a packet sent
//! twice would be the same bytes on the wire twice, and a replay that every
//! mix refuses. A resend is sealed anew each time.

mod book;
mod due;
mod limits;
mod wait;

pub use book::Ledger;
pub use limits::*;
pub use wait::{first_wait_ms, next_wait_ms};
