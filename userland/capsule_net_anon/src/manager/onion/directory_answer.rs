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

//! `finished`: the answer of an HSDir once it closes the stream, decoded and
//! checked as the descriptor of the service, cached, and the job moved on to
//! its introduction points.

use super::super::super::state::Manager;
use super::super::circuits::drop_circuit;
use super::super::job::{OnionJob, PowState, Stage};
use super::super::open::shuffle;
use super::give_up_hsdir;
use crate::crypto::x25519;
use crate::onion::cache::CacheKey;
use crate::onion::desc::decode;
use crate::onion::fetch::{body, Answer};
use crate::trace;

/// The HSDir closed the stream: whatever it sent is the whole answer.
pub(super) fn finished(
    state: &mut Manager,
    job: &mut OnionJob,
    stream_id: u16,
    now: u64,
) -> Result<(), u8> {
    let raw = state
        .streams
        .iter_mut()
        .find(|s| s.id == stream_id)
        .map(|s| core::mem::take(&mut s.inbound))
        .unwrap_or_default();
    let decoded = match body(&raw) {
        Ok(text) => {
            decode(text, &job.lookup.blinded, &job.lookup.subcredential, now, |ephemeral| {
                let key =
                    state.client_keys.iter().find(|(k, _)| k.identity == job.lookup.identity)?;
                x25519(key.0.secret(), ephemeral).ok()
            })
            .map_err(|why| {
                trace::say(why.said());
            })
        }
        Err(Answer::NotFound) => {
            trace::say(b"onion hsdir holds no descriptor for the service");
            Err(())
        }
        Err(_) => {
            trace::say(b"onion hsdir answer not usable");
            Err(())
        }
    };
    let Ok(descriptor) = decoded else {
        return give_up_hsdir(state, job, now);
    };
    if let Some(id) = job.circuit.take() {
        drop_circuit(state, id);
    }
    job.dir_stream = None;
    let lookup = &job.lookup;
    let key =
        CacheKey { identity: lookup.identity, blinded: lookup.blinded, period: lookup.period };
    state.desc_cache.insert(
        key,
        descriptor.revision,
        descriptor.lifetime,
        now,
        descriptor.intro_points.clone(),
        descriptor.pow,
    );
    job.intro_points = descriptor.intro_points;
    /* A refetched descriptor may carry a new seed; a puzzle under the old
     * one is dropped and the next introduction starts over. */
    if job.pow != descriptor.pow {
        job.pow_state = PowState::Idle;
    }
    job.pow = descriptor.pow;
    shuffle(&mut job.intro_points);
    job.from_cache = false;
    /* A rendezvous point established before a refetch is still good. */
    job.stage = if job.rend_ready { Stage::Introduce } else { Stage::Rendezvous };
    job.sent = false;
    trace::say_num(b"onion descriptor checked, introduction points", job.intro_points.len() as u64);
    Ok(())
}
