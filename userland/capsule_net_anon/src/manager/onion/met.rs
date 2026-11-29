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

//! RENDEZVOUS2 arrived: the service is reached.

use crate::cell::RELAY_BEGIN;
use crate::circuit::Hop;
use crate::crypto::wipe::wipe;
use crate::onion::cells::begin_onion;
use crate::trace;

use super::super::out::send_relay;
use super::super::state::Manager;
use super::job::Outcome;

/// RENDEZVOUS2: finish hs-ntor, add the service as the fourth hop and send
/// BEGIN for the caller's stream on it.
pub(super) fn met(state: &mut Manager, at: usize, index: usize, body: &[u8]) {
    let stream = state.onion[at].stream;
    /* The circuit becomes this stream's (circuit/isolation.rs). With it gone
     * there is no key to bind, and an unbound circuit would take any caller's
     * stream: the rendezvous is failed, before any key is derived. */
    let Some(iso) = state.streams.iter().find(|s| s.id == stream).map(|s| s.isolation) else {
        state.onion[at].outcome = Some(Outcome::Failed(1));
        return;
    };
    let job = &mut state.onion[at];
    let mut keys = match super::met_keys::keys(job, body) {
        Ok(Some(keys)) => keys,
        Ok(None) => return,
        Err(reason) => {
            job.outcome = Some(Outcome::Failed(reason));
            return;
        }
    };
    let (identity, port) = (job.lookup.identity, job.port);
    let circuit = &mut state.circuits[index];
    circuit.hops.push(Hop::onion(&keys));
    /* The hop keys are in the hop now. */
    wipe(&mut keys);
    circuit.service = Some(identity);
    circuit.isolation = Some(iso);
    let circuit_id = circuit.id;
    if send_relay(state, index, RELAY_BEGIN, stream, &begin_onion(port)).is_err() {
        state.onion[at].outcome = Some(Outcome::Failed(1));
        return;
    }
    if let Some(s) = state.streams.iter_mut().find(|s| s.id == stream) {
        s.circuit = circuit_id;
    }
    state.onion[at].outcome = Some(Outcome::Connected);
    trace::say_num(b"onion service reached, stream begin sent", stream as u64);
}
