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

//! The rendezvous point, and the wait for the service to reach it once
//! introduced (hs_client.c and hs_circuit.c on the client side).

use crate::onion::cells::RELAY_ESTABLISH_RENDEZVOUS;
use crate::path::draw_middle;
use crate::trace;

use super::super::out::send_relay;
use super::super::state::Manager;
use super::circuits::{drop_circuit, open, start, Unstarted};
use super::introduce::{give_up_intro, introduce};
use super::job::{OnionJob, Stage};

/// One rendezvous circuit, or one introduction and its answer, gets this
/// long; the service then gets as long again to reach the rendezvous point.
pub(super) const STEP_SECONDS: u64 = 15;
/// CONNECTREFUSED: the service could not be reached through any of its
/// introduction points.
pub(super) const REASON_CONNECTREFUSED: u8 = 3;

pub(super) fn step(state: &mut Manager, job: &mut OnionJob, now: u64) -> Result<(), u8> {
    match job.stage {
        Stage::Rendezvous => rendezvous(state, job, now),
        Stage::Introduce => introduce(state, job, now),
        Stage::Waiting => waiting(state, job, now),
        Stage::Directory => Ok(()),
    }
}

/*
 * The rendezvous point is any relay the client would use as a middle, drawn
 * apart from the guard. It learns nothing about which service is being
 * reached: it only matches a cookie.
 */
fn rendezvous(state: &mut Manager, job: &mut OnionJob, now: u64) -> Result<(), u8> {
    let Some(id) = job.rend else {
        let guard = state.guard.as_ref().ok_or(REASON_CONNECTREFUSED)?.relay.clone();
        let point =
            draw_middle(&state.relays, &state.weights, &[&guard]).ok_or(REASON_CONNECTREFUSED)?;
        job.rend = match start(state, &point) {
            Ok(id) => Some(id),
            Err(Unstarted::Link) => return Ok(()),
            Err(Unstarted::Path) => return Err(REASON_CONNECTREFUSED),
        };
        job.rendezvous_point = Some(point);
        job.sent = false;
        job.step_deadline = now.saturating_add(STEP_SECONDS);
        return Ok(());
    };
    if now >= job.step_deadline {
        trace::say_num(b"onion rendezvous point not established in time", id as u64);
        return restart_rendezvous(state, job);
    }
    match open(state, id) {
        None => restart_rendezvous(state, job),
        Some(false) => Ok(()),
        Some(true) if job.sent => Ok(()),
        Some(true) => {
            let index =
                state.circuits.iter().position(|c| c.id == id).ok_or(REASON_CONNECTREFUSED)?;
            let cookie = job.cookie;
            if send_relay(state, index, RELAY_ESTABLISH_RENDEZVOUS, 0, &cookie).is_err() {
                return restart_rendezvous(state, job);
            }
            job.sent = true;
            Ok(())
        }
    }
}

/// Drop the rendezvous circuit and build another; the overall deadline
/// bounds how often.
pub(super) fn restart_rendezvous(state: &mut Manager, job: &mut OnionJob) -> Result<(), u8> {
    if let Some(id) = job.rend.take() {
        drop_circuit(state, id);
    }
    if let Some(id) = job.circuit.take() {
        drop_circuit(state, id);
    }
    /* A refetch in progress keeps going; only the rendezvous point is
     * built again. */
    if job.stage != Stage::Directory {
        job.stage = Stage::Rendezvous;
    }
    job.rend_ready = false;
    job.sent = false;
    job.ephemeral = None;
    job.introduced = None;
    Ok(())
}

/// Introduced: the service has STEP_SECONDS to reach the rendezvous point.
/// One that does not is tried through the next introduction point, with the
/// same cookie, which the rendezvous point still holds.
fn waiting(state: &mut Manager, job: &mut OnionJob, now: u64) -> Result<(), u8> {
    if job.rend.is_none_or(|id| open(state, id) != Some(true)) {
        return restart_rendezvous(state, job);
    }
    if job.step_deadline == 0 {
        job.step_deadline = now.saturating_add(STEP_SECONDS);
    }
    if now >= job.step_deadline {
        trace::say(b"onion service did not reach the rendezvous point in time");
        job.stage = Stage::Introduce;
        return give_up_intro(state, job, now);
    }
    Ok(())
}
