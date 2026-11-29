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

//! Whether a general circuit is started on this turn, and whether it is the
//! warm one.

use crate::circuit::spare::build;
use crate::circuit::{CircuitStage, Purpose};
use crate::protocol::CIRCUIT_MAX;

use super::state::Manager;

/// `Some(warm)` when a general circuit is started now: the network is up,
/// the table has room, and either the warm circuit is wanted, a stream
/// `waited` for a circuit it may ride, or fewer than SPARE unbound ones are
/// held for the next app (circuit/spare.rs). `None` otherwise.
pub(super) fn start(state: &Manager, now: u64, waited: bool) -> Option<bool> {
    let general = state.circuits.iter().filter(|c| c.purpose == Purpose::General).count();
    if !state.usable_at(now) || general >= CIRCUIT_MAX {
        return None;
    }
    let spare = state
        .circuits
        .iter()
        .filter(|c| c.purpose == Purpose::General && !c.warm && c.isolation.is_none())
        .filter(|c| matches!(c.stage, CircuitStage::Handshaking | CircuitStage::Open))
        .count();
    let warm = !waited && super::warm::wanted(state, now, general);
    (warm || build(general, spare, waited, CIRCUIT_MAX)).then_some(warm)
}
