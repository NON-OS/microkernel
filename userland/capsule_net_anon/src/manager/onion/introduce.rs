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

//! The introduction points, tried one at a time until the service answers
//! through one (hs_client.c on the client side).

use crate::onion::desc::IntroPoint;
use crate::path::{Family, Flags, Relay};
use crate::trace;

use super::super::state::Manager;
use super::circuits::{drop_circuit, open, start, Unstarted};
use super::intro_cell::send_introduce;
use super::job::{OnionJob, Stage};
use super::pow;
use super::rendezvous::{restart_rendezvous, REASON_CONNECTREFUSED, STEP_SECONDS};

pub(super) fn introduce(state: &mut Manager, job: &mut OnionJob, now: u64) -> Result<(), u8> {
    if job.rend.is_none_or(|id| open(state, id) != Some(true)) {
        return restart_rendezvous(state, job);
    }
    let Some(id) = job.circuit else {
        return next_intro(state, job, now);
    };
    /* The puzzle is solved while the introduction circuit builds, and the
     * step clock waits for it: the circuit is not late while we are the
     * ones still working. */
    let ready = pow::ready(job, now, STEP_SECONDS);
    if !ready {
        job.step_deadline = job.step_deadline.max(now.saturating_add(STEP_SECONDS));
    }
    if now >= job.step_deadline {
        trace::say_num(b"onion introduction not answered in time", id as u64);
        return give_up_intro(state, job, now);
    }
    match open(state, id) {
        None => give_up_intro(state, job, now),
        Some(false) => Ok(()),
        Some(true) if job.sent || !ready => Ok(()),
        Some(true) => send_introduce(state, job, id, now),
    }
}

fn next_intro(state: &mut Manager, job: &mut OnionJob, now: u64) -> Result<(), u8> {
    while let Some(point) = job.intro_points.pop() {
        match start(state, &as_relay(&point)) {
            Ok(id) => {
                job.circuit = Some(id);
                job.introduced = Some(point);
                job.sent = false;
                job.step_deadline = now.saturating_add(STEP_SECONDS);
                return Ok(());
            }
            Err(Unstarted::Link) => {
                job.intro_points.push(point);
                return Ok(());
            }
            Err(Unstarted::Path) => {}
        }
    }
    if job.from_cache {
        /* Cached points that all fail: the service has published new ones.
         * Forget the entry and ask the HSDirs before giving up. */
        trace::say(b"onion cached introduction points all failed, refetching the descriptor");
        state.desc_cache.forget(&job.lookup.blinded, job.lookup.period);
        job.from_cache = false;
        job.stage = Stage::Directory;
        return Ok(());
    }
    trace::say(b"onion service unreachable through every introduction point");
    Err(REASON_CONNECTREFUSED)
}

pub(super) fn give_up_intro(state: &mut Manager, job: &mut OnionJob, now: u64) -> Result<(), u8> {
    if let Some(id) = job.circuit.take() {
        drop_circuit(state, id);
    }
    /* A point that did not get us through raises the effort of the next puzzle,
     * whether it failed before or after the introduction went out. A
     * solution not yet sent is kept: its nonce has not been spent. */
    if job.introduced.is_some() {
        job.unreachable = job.unreachable.saturating_add(1);
    }
    job.ephemeral = None;
    job.introduced = None;
    next_intro(state, job, now)
}

/// An introduction point as a relay to extend to. It need not be in the
/// consensus: the descriptor names it, and the EXTEND2 to it carries all
/// three identities, so a relay at that address with other keys refuses.
fn as_relay(point: &IntroPoint) -> Relay {
    Relay {
        address: point.address,
        or_port: point.port,
        rsa_identity: point.rsa_identity,
        ed25519_identity: point.ed25519_identity,
        ntor_onion_key: point.onion_key,
        flags: Flags::default(),
        weight: 0,
        exits_web: false,
        family: Family::NONE,
    }
}
