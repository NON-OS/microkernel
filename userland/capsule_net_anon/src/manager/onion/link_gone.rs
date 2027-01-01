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

//! What a lookup does when the link to the guard goes under it.

extern crate alloc;

use alloc::vec::Vec;

use super::super::state::Manager;
use super::job::{OnionJob, PowState, Stage};

/// The link and every circuit on it are gone. Nothing of a stream still
/// being looked up has reached its service, so the lookup starts over on
/// the next link, inside the time it was first given; every responsible
/// HSDir is asked anew, as none was at fault. A lookup already decided ends
/// with its stream. A stream whose BEGIN on a kept circuit had no answer
/// reached nothing either, and is looked up at the next turn (begun.rs).
/// The streams that go on, by id.
pub fn link_gone(state: &mut Manager) -> Vec<u16> {
    let mut going_on = super::begun::link_gone(state);
    state.onion.retain(|job| job.outcome.is_none());
    state.onion.iter_mut().for_each(start_over);
    going_on.extend(state.onion.iter().map(|job| job.stream));
    going_on
}

fn start_over(job: &mut OnionJob) {
    job.stage = Stage::Directory;
    job.hsdirs.clear();
    job.ring_waits = true;
    job.circuit = None;
    job.dir_stream = None;
    job.rend = None;
    job.rend_ready = false;
    job.rendezvous_point = None;
    job.ephemeral = None;
    job.introduced = None;
    job.pow_state = PowState::Idle;
    job.sent = false;
}
