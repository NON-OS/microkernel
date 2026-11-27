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

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use nonos_libc::mk_uptime_ms;
use spin::Mutex;

use super::link_health::{LinkHealth, Lost, State};
use crate::gateway_client;
use crate::setup;
use crate::trace;

static CONNECTED: AtomicBool = AtomicBool::new(false);
static NEXT: AtomicUsize = AtomicUsize::new(0);
/// When to dial, and when to stop (link_health.rs).
static HEALTH: Mutex<LinkHealth> = Mutex::new(LinkHealth::new());

/// Whether a gateway is bound.
pub fn connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

/// Whether the mixnet is unavailable: links kept failing before they proved
/// themselves, and nothing is dialled until the cooldown ends.
pub fn unavailable() -> bool {
    matches!(HEALTH.lock().state(), State::Unavailable { .. })
}

/// Something sealed under our keys came back through the bound link, so it
/// carries what we seal: losing it later is a loss, not a refusal.
pub fn link_proven() {
    HEALTH.lock().proven();
}

/// The gateway answered something we sent with an error. Enough of them and
/// the link is dropped as one that refused us.
pub fn gateway_refused() {
    let drop_it = HEALTH.lock().refused_send();
    if drop_it {
        trace::say(b"gateway keeps refusing what we send, dropping the link");
        gateway_lost();
    }
}

/// Report that the bound gateway stopped accepting bytes.
///
/// A link that had proven itself is dialled again at once. One that never
/// did (a gateway that registers us and then refuses what we seal under the
/// key it derived) counts as a failure, and enough of them in a row make the
/// mixnet unavailable for a cooldown (link_health.rs).
pub fn gateway_lost() {
    let was_bound = CONNECTED.swap(false, Ordering::Relaxed);
    // The key belonged to the link that went away; the next one registers anew.
    crate::state::clear_gateway_shared_key();
    // What was queued for it was sealed for that link; its clients are told.
    super::outbound::lost();
    // Several callers can notice one loss; it is counted once.
    if !was_bound {
        return;
    }
    match HEALTH.lock().lost(mk_uptime_ms()) {
        Lost::Worked => {}
        Lost::Unproven { failures } => {
            trace::say_num(b"gateway link lost before it carried anything back, in a row", failures as u64)
        }
        Lost::Unavailable { until } => unavailable_until(until),
    }
}

fn unavailable_until(until: i64) {
    trace::say_num(
        b"mixnet unavailable: links keep failing before they carry anything back; next try, uptime s",
        (until / 1000) as u64,
    );
}

/// Try one bootstrap candidate while nothing is asking to be served.
///
/// One per idle tick, not the whole list at boot: each stage waits a real
/// round trip, and everything downstream waits on this capsule.
pub fn connect_tick() {
    if CONNECTED.load(Ordering::Relaxed) || !HEALTH.lock().may_dial(mk_uptime_ms()) {
        return;
    }
    let index = NEXT.fetch_add(1, Ordering::Relaxed);
    if gateway_client::connect_candidate(setup::tcp_port(), index) {
        HEALTH.lock().linked(mk_uptime_ms());
        CONNECTED.store(true, Ordering::Relaxed);
        return;
    }
    if let Some(until) = HEALTH.lock().refused(mk_uptime_ms()) {
        unavailable_until(until);
    }
}
