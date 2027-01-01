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

//! The parts of opening an onion stream that look nothing up: finding a
//! kept rendezvous circuit, filing the stream, drawing the cookie.

use nonos_libc::random_fill;

use crate::circuit::CircuitStage;
use crate::circuit::{may_ride, Isolation};
use crate::onion::cells::COOKIE_BYTES;
use crate::stream::Stream;

use super::super::state::Manager;
use super::super::warm_rule::spent;

/// The index of a rendezvous circuit to `service` that is open, still fresh,
/// not spent by a BEGIN it left unanswered (begun.rs), and carries an
/// isolation key `iso` may ride.
pub(super) fn kept(state: &Manager, service: &[u8; 32], iso: Isolation, now: u64) -> Option<usize> {
    state.circuits.iter().position(|c| {
        c.service == Some(*service)
            && may_ride(c.isolation, iso)
            && c.stage == CircuitStage::Open
            && !spent(c.warm, c.failures, c.opened_at, now)
    })
}

/// File stream `id` on `circuit` (zero while a lookup finds one) for
/// `owner`, under `iso`.
pub(super) fn file_stream(state: &mut Manager, id: u16, circuit: u32, owner: u32, iso: Isolation) {
    let mut stream = Stream::new(id, circuit);
    stream.owner = owner;
    stream.isolation = iso;
    state.streams.push(stream);
    state.next_stream = id;
}

/// A fresh rendezvous cookie, or `None` when the random source falls short.
pub(super) fn rendezvous_cookie() -> Option<[u8; COOKIE_BYTES]> {
    let mut cookie = [0u8; COOKIE_BYTES];
    (random_fill(&mut cookie[..]) == cookie.len() as i64).then_some(cookie)
}
