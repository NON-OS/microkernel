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
//! The sender. Every packet for the gateway waits here for the sending
//! clock, and when none waits the clock sends cover, so the link carries the
//! same Poisson stream whether or not anyone is using it (step.rs). A send
//! is answered when its frames are queued; if a frame later cannot be
//! written, the link is dropped, everything queued goes with it, and the
//! next OP_SEND on that session returns E_NO_TCP once (`take_failure`).

extern crate alloc;

mod cover;
mod done;
mod jobs;
mod queue;
mod rate;
mod send;
mod shared;
mod step;

pub use done::Done;
pub use jobs::{enqueue, lost, take_failure};
pub use queue::Frame;
pub use rate::{profile_code, set_profile};
pub use send::{next_tick_ms, tick, wait_ms};
