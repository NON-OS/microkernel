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

//! `connect_tick`: dial one gateway candidate per idle tick while unbound, allowed
//! and holding a lease;
//! `gateway_lost` clears the shared key and counts the loss once.

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::link_state;
use crate::gateway_client;
use crate::setup;

static CONNECTED: AtomicBool = AtomicBool::new(false);
static NEXT: AtomicUsize = AtomicUsize::new(0);
static OFFLINE: AtomicBool = AtomicBool::new(false);

/// Whether a gateway is bound.
pub fn connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

/// Whether the last idle turn found no lease, and so dialled nothing.
pub fn offline() -> bool {
    OFFLINE.load(Ordering::Relaxed) && !CONNECTED.load(Ordering::Relaxed)
}

/// Report that the bound gateway stopped accepting bytes.
///
/// A link that had proven itself is dialled again at once. One that never
/// did (a gateway that registers the client and then refuses what it seals
/// under the key the gateway derived) counts as a failure, and enough of
/// them in a row make the mixnet unavailable for a cooldown (link_health).
pub fn gateway_lost() {
    let was_bound = CONNECTED.swap(false, Ordering::Relaxed);
    // The key belonged to the link that went away; the next one registers anew.
    crate::state::clear_gateway_shared_key();
    // What was queued for it was sealed for that link; its clients are told.
    super::outbound::lost();
    // Several callers can notice one loss; it is counted once.
    if was_bound {
        link_state::lost();
    }
}

/// Try one bootstrap candidate while nothing is asking to be served.
///
/// One per idle tick, not the whole list at boot: each stage waits a real
/// round trip, and everything downstream waits on this capsule.
pub fn connect_tick() {
    if CONNECTED.load(Ordering::Relaxed) {
        return;
    }
    // With no lease every dial fails, and those failures are the network's:
    // counted, they would hold the mixnet unavailable long after it is back.
    if crate::directory_sync::lease_held().is_err() {
        OFFLINE.store(true, Ordering::Relaxed);
        return;
    }
    if OFFLINE.swap(false, Ordering::Relaxed) {
        link_state::network_back();
    }
    if !link_state::may_dial() {
        return;
    }
    let index = NEXT.fetch_add(1, Ordering::Relaxed);
    if gateway_client::connect_candidate(setup::tcp_port(), index) {
        link_state::linked();
        CONNECTED.store(true, Ordering::Relaxed);
        return;
    }
    link_state::refused();
}
