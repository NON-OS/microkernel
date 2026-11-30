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

//! Installing a verified consensus, or on a refresh refusing one no newer.

use crate::directory::consensus::Consensus;
use crate::trace;

use super::fetch_rule::{newer, NOT_NEWER_SECONDS};
use super::state::{Bootstrap, Manager, NextConsensus};

/// Take `doc` and start joining microdescriptors onto it. On a refresh a
/// consensus no newer than the one in hand is refused before anything is
/// touched: the entries, the microdescriptors and what is missing stay as
/// they were, nothing is asked for, and the fetch is tried again later. It
/// is also the rollback guard: a replayed older consensus is never installed.
pub fn install(state: &mut Manager, doc: Consensus, now: u64) {
    if state.refreshing && !newer(state.valid_after, doc.valid_after) {
        trace::say(b"fetched consensus is no newer than the one in hand");
        (state.refreshing, state.bootstrap) = (false, Bootstrap::Ready);
        state.retry_after = now.saturating_add(NOT_NEWER_SECONDS);
        return;
    }
    trace::say_num(b"consensus relays", doc.entries.len() as u64);
    state.entries = doc.entries;
    if state.refreshing {
        // The relays in hand still serve under the consensus they came from.
        state.next = Some(NextConsensus {
            valid_after: doc.valid_after,
            fresh_until: doc.fresh_until,
            valid_until: doc.valid_until,
            weights: doc.weights,
            signatures: doc.verified_signatures,
            srv_current: doc.srv_current,
            srv_previous: doc.srv_previous,
        });
    } else {
        state.weights = doc.weights;
        state.valid_after = doc.valid_after;
        state.fresh_until = doc.fresh_until;
        state.srv_current = doc.srv_current;
        state.srv_previous = doc.srv_previous;
        state.valid_until = doc.valid_until;
        state.consensus_signatures = doc.verified_signatures;
    }
    state.missing = super::relays::carry_over(&mut state.entries, &mut state.micro);
    trace::say_two(b"microdescs held and to fetch", state.micro.len() as u64, state.missing as u64);
    state.dir.micro = 0;
    state.authority_cursor = state.authority_cursor.wrapping_add(1);
    state.bootstrap = Bootstrap::Joining;
}
