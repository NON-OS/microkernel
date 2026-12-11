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
//! the readiness hop of net.core, its own source: the watch table and doorbell
//! writer it mounts from net.sockets, its key, its wire bodies and the
//! engine that runs the hop with the stack left out. The doorbell reader
//! and the table census are mounted too, so a proof reads what was sent
//! as a receiver would and counts what the table holds.

#[path = "../../../sockets_proofs/src/watch/census.rs"]
pub mod census;
#[path = "../../../capsule_net_sockets/src/watch/doorbell.rs"]
pub mod doorbell;
#[path = "../../../capsule_net_sockets/src/watch/doorbell_read.rs"]
pub mod doorbell_read;
#[path = "../../../capsule_net_sockets/src/watch/sweep.rs"]
pub mod sweep;
#[path = "../../../capsule_net_sockets/src/watch/table/mod.rs"]
pub mod table;

#[path = "../../../capsule_net_core/src/watch/body.rs"]
pub mod body;
#[path = "../../../capsule_net_core/src/watch/engine.rs"]
pub mod engine;
#[path = "../../../capsule_net_core/src/watch/key.rs"]
pub mod key;

#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod engine_model_tests;
#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod smoltcp_tests;
