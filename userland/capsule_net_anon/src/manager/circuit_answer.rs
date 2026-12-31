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

//! Finishing a hop when its reply arrives, and asking for the next one.

use nonos_libc::mk_uptime_ms;

use crate::cell::Cell;
use crate::circuit::{
    answer, ask_extend, destroy, BuildError, CircuitStage, Pending, Purpose, HOP_MS,
};
use crate::protocol::HOPS;
use crate::trace;

use super::link_lost::lost;
use super::state::Manager;

/// `cell` arrived for the circuit at `index`, which is being built.
pub fn arrived(state: &mut Manager, index: usize, mut cell: Cell, now: u64) {
    let Manager { link, circuits, .. } = state;
    let circuit = &mut circuits[index];
    let Some(pending) = circuit.pending.take() else {
        return failed(state, index, BuildError::Protocol);
    };
    match answer(&mut cell, &mut circuit.hops, |reply| pending.handshake.finish(reply).ok()) {
        Ok(hop) => circuit.hops.push(hop),
        Err(why) => return failed(state, index, why),
    }
    trace::say_num(b"circuit hop up", circuit.hops.len() as u64);
    if circuit.hops.len() == HOPS {
        circuit.stage = CircuitStage::Open;
        circuit.opened_at = now;
        trace::say_num(b"circuit open", circuit.id as u64);
        return;
    }
    let Some(link) = link.as_mut() else { return failed(state, index, BuildError::Link) };
    let next = circuit.path[circuit.hops.len()].clone();
    match ask_extend(link, circuit.id, &mut circuit.hops, &next) {
        Ok(handshake) => {
            let deadline = mk_uptime_ms().saturating_add(HOP_MS);
            circuit.pending = Some(Pending { handshake, deadline });
        }
        Err(why) => failed(state, index, why),
    }
}

/*
 * A build whose first hop came up shows that the guard still answers, so the
 * link is good and only this path is not: a relay further on refused it or
 * said nothing. That circuit ends alone and the ones beside it keep their
 * streams. With no hop up the guard itself refused or is silent, and the
 * link is opened anew.
 *
 * An onion circuit ends at a relay the service chose, or at one picked for
 * one lookup, and those fail far more often than a general path: its lookup
 * tries another. A guard that says nothing to it, or a link that takes no
 * write, is no fault of that relay, and the link is opened anew for it too.
 */
pub fn failed(state: &mut Manager, index: usize, why: BuildError) {
    let circuit = &state.circuits[index];
    trace::say_num(why.said(), circuit.id as u64);
    let guard_answers = why != BuildError::Link && !circuit.hops.is_empty();
    let onion = circuit.purpose == Purpose::Onion;
    let refused = onion && !matches!(why, BuildError::Link | BuildError::Timeout);
    if refused || guard_answers {
        return end_alone(state, index);
    }
    lost(state);
}

/// End the circuit at `index` and nothing else on the link. Its id is never
/// reused, so a stray cell for it later is not routed.
fn end_alone(state: &mut Manager, index: usize) {
    let id = state.circuits[index].id;
    if let Some(link) = state.link.as_mut() {
        let _ = link.send(&destroy(id).encode());
    }
    state.circuits[index].stage = CircuitStage::Dead;
    state.circuits[index].pending = None;
    super::end_streams::end_streams(state, index);
}
