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

//! A stream sent down a kept rendezvous circuit, until the service answers
//! its BEGIN.
//!
//! The circuit is taken on trust: it was working when it was kept. If the
//! service stays silent, the stream is looked up as a new one would be,
//! under the same id and inside the time its open was first given, and the
//! circuit takes no more streams. If the link goes before an answer, the
//! same: nothing of the stream reached the service. Its bytes wait with the
//! caller until the answer comes (out/send_data.rs), so a lookup in its place
//! has sent nothing twice.

use crate::stream::{StreamStage, REASON_NOROUTE};
use crate::trace;

use super::super::state::Manager;
use super::super::warm_rule::failures_max;
use super::open::job;

/// How long a BEGIN on a kept circuit waits for its answer. It leaves most
/// of LOOKUP_SECONDS to the lookup that follows a silent one.
pub(super) const BEGUN_SECONDS: u64 = 10;

/// A BEGIN sent on a kept rendezvous circuit and not yet answered.
pub struct Begun {
    pub stream: u16,
    /// The kept circuit, by id; zero once the link took it.
    pub circuit: u32,
    pub service: [u8; 32],
    pub port: u16,
    /// When the BEGIN counts as unanswered.
    pub answer_by: u64,
    /// When the open is given up on, lookup or not.
    pub deadline: u64,
}

/// Each turn: let go of the BEGINs answered or whose stream went, and look
/// up the streams of the ones left unanswered.
pub(super) fn tick(state: &mut Manager, now: u64) {
    if state.begun.is_empty() {
        return;
    }
    for begun in core::mem::take(&mut state.begun) {
        if !waits(state, &begun) {
            continue;
        }
        if now < begun.answer_by {
            state.begun.push(begun);
            continue;
        }
        silent(state, begun.circuit);
        relook(state, &begun, now);
    }
}

/// The link and its circuits are gone: each BEGIN still unanswered waits no
/// more, and its stream goes on to be looked up. The streams that go on.
pub(super) fn link_gone(state: &mut Manager) -> alloc::vec::Vec<u16> {
    let mut begun = core::mem::take(&mut state.begun);
    begun.retain(|b| waits(state, b));
    for mut b in begun {
        if let Some(s) = state.streams.iter_mut().find(|s| s.id == b.stream) {
            s.circuit = 0;
        }
        (b.circuit, b.answer_by) = (0, 0);
        state.begun.push(b);
    }
    state.begun.iter().map(|b| b.stream).collect()
}

/// Whether the stream of `begun` is still on its circuit with no answer.
fn waits(state: &Manager, begun: &Begun) -> bool {
    state.streams.iter().any(|s| {
        s.id == begun.stream && s.circuit == begun.circuit && s.stage == StreamStage::Opening
    })
}

/// The circuit said nothing to a BEGIN: it is spent, takes no new stream,
/// and goes once the streams it carries are done (retire.rs).
fn silent(state: &mut Manager, circuit: u32) {
    if let Some(c) = state.circuits.iter_mut().find(|c| c.id == circuit) {
        c.failures = failures_max(c.warm);
        trace::say_num(b"kept onion circuit did not answer a begin", circuit as u64);
    }
}

/// Start a lookup for the stream of `begun`, under its id; with none to be
/// had, the stream ends.
fn relook(state: &mut Manager, begun: &Begun, now: u64) {
    let started = job(state, &begun.service, begun.stream, begun.port, now, begun.deadline);
    let Some(stream) = state.streams.iter_mut().find(|s| s.id == begun.stream) else { return };
    stream.circuit = 0;
    match started {
        Ok(job) => {
            state.onion.push(job);
            trace::say_num(b"onion begin unanswered, lookup started", begun.stream as u64);
        }
        Err(_) => {
            stream.stage = StreamStage::Ended(REASON_NOROUTE);
            trace::say_num(b"onion begin unanswered, no lookup to start", begun.stream as u64);
        }
    }
}
