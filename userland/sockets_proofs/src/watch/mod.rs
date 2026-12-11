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
//! net.sockets' watch table and doorbell format, its own source file by
//! file, with what only a proof asks of the table (census.rs) beside it.

#[path = "../../../capsule_net_sockets/src/watch/body.rs"]
pub mod body;
#[path = "../../../capsule_net_sockets/src/watch/doorbell.rs"]
pub mod doorbell;
#[path = "../../../capsule_net_sockets/src/watch/doorbell_read.rs"]
pub mod doorbell_read;
#[path = "../../../capsule_net_sockets/src/watch/fan.rs"]
pub mod fan;
#[path = "../../../capsule_net_sockets/src/watch/rearm.rs"]
pub mod rearm;
#[path = "../../../capsule_net_sockets/src/watch/serve.rs"]
pub mod serve;
#[path = "../../../capsule_net_sockets/src/watch/sweep.rs"]
pub mod sweep;
#[path = "../../../capsule_net_sockets/src/watch/table/mod.rs"]
pub mod table;
#[path = "../../../capsule_net_sockets/src/watch/waiter_gone.rs"]
pub mod waiter_gone;

pub mod census;

pub use serve::tell;
