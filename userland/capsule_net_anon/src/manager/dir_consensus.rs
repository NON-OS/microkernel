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

//! Fetching a consensus and proving the authorities signed it, one authority
//! at a time.

extern crate alloc;

use alloc::vec::Vec;

use crate::directory::authority::AUTHORITIES;
use crate::directory::consensus::Consensus;
use crate::directory::fetch::CONSENSUS_PATH;

use super::availability::Why;
use super::dir_job::{turn, Turn};
use super::dir_verified::verified;
use super::state::Manager;

/// What one authority's consensus came to.
pub(super) enum Fetched {
    /// Signed by a quorum and inside its window.
    Doc(Consensus),
    /// Short of its quorum, and naming signing keys the client holds no
    /// certificate for: those authorities, to be asked again.
    Unheld(Vec<usize>),
    /// Signed by a quorum and inside its window, but computed with a method
    /// older than `MIN_METHOD` or requiring a subprotocol this client does
    /// not speak. Every authority serves the same document, so asking the
    /// rest would only fetch it again.
    Outdated,
    /// Signed by a quorum but outside its validity window: an old document,
    /// or this machine's clock. Asked again like Nothing, and said as stale,
    /// never as a quorum failure and never as outdated.
    Expired,
    /// Nothing usable from any authority this sweep.
    Nothing,
}

/// Advance the sweep by one turn. `None` while it runs; `Some` once an
/// authority's consensus verified, or named keys not held, or every
/// authority was asked and none gave either.
pub(super) fn sweep(state: &mut Manager, now: u64) -> Option<Fetched> {
    let authority = &AUTHORITIES[state.dir.sweep];
    if state.dir.sweep == 0 {
        state.dir.heard = false;
    }
    let fetched = match turn(state, authority.address, authority.dir_port, CONSENSUS_PATH) {
        Turn::Busy => return None,
        Turn::Got(body) => {
            state.dir.heard = true;
            verified(&body, &state.certs, now)
        }
        Turn::Missed => Fetched::Nothing,
    };
    state.dir.sweep += 1;
    /* Every authority serves the same document: an expired one is not worth
     * asking the rest for either. */
    if !matches!(fetched, Fetched::Nothing) || state.dir.sweep >= AUTHORITIES.len() {
        state.dir.sweep = 0;
        if matches!(fetched, Fetched::Nothing) {
            state.last = Some(if state.dir.heard { Why::NoQuorum } else { Why::NoAuthority });
        }
        return Some(fetched);
    }
    None
}
