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

//! The audio server's stream table and the ring each stream feeds, from
//! capsule source. Their own style is allowed on the include rather than
//! restyled here.

#[allow(
    dead_code,
    clippy::new_without_default,
    clippy::len_without_is_empty,
    clippy::needless_range_loop
)]
#[path = "../../../capsule_audio/src/server/ring.rs"]
pub mod ring;
#[allow(dead_code, clippy::new_without_default)]
#[path = "../../../capsule_audio/src/server/streams.rs"]
pub mod streams;
// The request header decode and the replies the server answers with.
#[path = "../../../capsule_audio/src/server/proto.rs"]
pub mod proto;
#[path = "../../../capsule_audio/src/server/pump_rule.rs"]
pub mod pump_rule;
#[path = "../../../capsule_audio/src/server/refuse_rule.rs"]
pub mod refuse_rule;
// How the server reads a sink driver's replies, its output status among them.
#[allow(dead_code)]
#[path = "../../../capsule_audio/src/sink/wire.rs"]
pub mod wire;
// The rule that leaves a driver that missed an answer alone for a while.
#[path = "../../../capsule_audio/src/sink/quiet.rs"]
pub mod quiet;
// The pump that keeps the driver fed, run in play_tests against the
// drivers of `crate::sim` through the server's own sink client.
#[cfg(test)]
mod play_tests;
#[cfg(test)]
#[path = "../../../capsule_audio/src/server/pump.rs"]
pub mod pump;
#[path = "../../../capsule_audio/src/server/pump_ahead.rs"]
pub mod pump_ahead;
#[cfg(test)]
#[path = "../../../capsule_audio/src/server/pump_gate.rs"]
mod pump_gate;
#[cfg(test)]
#[path = "../../../capsule_audio/src/server/pump_mix.rs"]
mod pump_mix;
#[cfg(test)]
#[path = "../../../capsule_audio/src/server/pump_state.rs"]
mod pump_state;
