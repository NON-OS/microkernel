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
//! Readiness this stack pushes to whoever watches what it holds: a
//! connection, a listener or a bound UDP port, each named by its owner.
//!
//! net.sockets watches the transport objects behind its clients' sockets
//! here and fans what it is told out to their waiting threads; a capsule
//! that holds connections itself may watch them the same way. The rules
//! are net.sockets' own watch table, mounted from its source so both hops
//! run one table: WATCH answers the level now and arms what is not ready,
//! a direction that falls is armed again, HUP once, one doorbell
//! outstanding per waiter, and what a lost doorbell carried comes back in
//! the reply of the next ARM.

#[path = "../../../capsule_net_sockets/src/watch/doorbell.rs"]
pub mod doorbell;
#[path = "../../../capsule_net_sockets/src/watch/sweep.rs"]
pub mod sweep;
#[path = "../../../capsule_net_sockets/src/watch/table/mod.rs"]
pub mod table;

pub mod body;
pub mod engine;
mod glue;
pub mod key;

pub use glue::{arm, forget_ended, sweep, unwatch, watch, CAP};
