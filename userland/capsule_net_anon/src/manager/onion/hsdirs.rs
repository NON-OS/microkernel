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

//! The HSDirs a lookup asks, in a random order.

extern crate alloc;

use alloc::vec::Vec;

use nonos_libc::random_fill;

use crate::onion::lookup::Lookup;
use crate::onion::period::Clock;
use crate::path::Relay;

use super::super::state::Manager;

/// The responsible HSDirs for `lookup`, in a random order, so the load of
/// the lookups of one service is spread across them as a Tor client spreads it.
pub(super) fn responsible(state: &Manager, lookup: &Lookup, clock: &Clock) -> Vec<Relay> {
    let ring: Vec<&Relay> = state.relays.iter().filter(|r| r.flags.hsdir && r.usable()).collect();
    let ids: Vec<[u8; 32]> = ring.iter().map(|r| r.ed25519_identity).collect();
    let Some(picked) = lookup.hsdirs(clock, state.srv_current, state.srv_previous, &ids) else {
        return Vec::new();
    };
    let mut out: Vec<Relay> = picked.iter().map(|i| ring[*i].clone()).collect();
    shuffle(&mut out);
    out
}

/// The same, by the clock of the consensus held now.
pub(super) fn hsdirs_now(state: &Manager, lookup: &Lookup) -> Vec<Relay> {
    let clock = Clock {
        valid_after: state.valid_after,
        interval: state.fresh_until.saturating_sub(state.valid_after),
    };
    responsible(state, lookup, &clock)
}

pub(super) fn shuffle<T>(items: &mut [T]) {
    for i in (1..items.len()).rev() {
        let mut bytes = [0u8; 8];
        if random_fill(&mut bytes[..]) != bytes.len() as i64 {
            return;
        }
        let j = (u64::from_le_bytes(bytes) % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}
