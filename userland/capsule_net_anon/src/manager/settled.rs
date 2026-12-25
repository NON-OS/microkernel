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

//! Whether Tor is up with nothing to do but wait (server/settled_idle.rs).

use crate::circuit::CircuitStage;
use crate::stream::StreamStage;

use super::state::{Bootstrap, Manager};

/// True when the directory is ready and not being fetched, a link is open,
/// no circuit is being built and none would be started at `now`, and no
/// stream is open or opening and no onion lookup runs.
pub fn settled(state: &Manager, now: u64) -> bool {
    state.bootstrap == Bootstrap::Ready
        && !state.refreshing
        && state.dir.job.is_none()
        && state.link.is_some()
        && state.onion.is_empty()
        && state.streams.iter().all(|s| matches!(s.stage, StreamStage::Ended(_)))
        && !state.circuits.iter().any(|c| c.stage == CircuitStage::Handshaking)
        && super::circuit_start::start(state, now, false).is_none()
}
