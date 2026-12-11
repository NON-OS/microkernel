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

//! The kernel calls the mounted capsule_linux files make, over state a
//! test or fuzz target sets: a guest memory to read (peer.rs) and the
//! replies parked threads are answered with (foreign.rs). Per thread, so
//! tests running side by side never see those of each other.

mod foreign;
/* The frame of a refused call, as the capsule is handed it. */
#[path = "../../../libc/src/foreign_frame.rs"]
mod foreign_frame;
pub mod peer;

pub use foreign::{mk_foreign_reply, set_gone, take_replies};
pub use foreign_frame::{ForeignFrame, FOREIGN_NR_DIED, FOREIGN_NR_INTERRUPTED};
