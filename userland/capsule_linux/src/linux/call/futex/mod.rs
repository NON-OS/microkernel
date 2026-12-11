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

//! `futex`, entirely in this capsule.
//!
//! A waiter is a guest thread already parked inside its trap, so the wait
//! is the absence of a reply and the wake is the reply. The kernel needs
//! to know nothing about it. What the call asks for is decoded and checked
//! in `futex_op`, which the host proofs hold.

mod call;
mod futex2;
mod wait;
mod waitv;
mod wake_op;

pub use call::futex;
pub use futex2::{futex_requeue, futex_wait, futex_wake};
pub use waitv::futex_waitv;
