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

//! net.nym one gateway link dial state (link_health), and its lines.

use nonos_libc::mk_uptime_ms;
use spin::Mutex;

use super::link_health::{LinkHealth, Lost, State};
use crate::trace;

static HEALTH: Mutex<LinkHealth> = Mutex::new(LinkHealth::new());

/// Whether links kept failing and nothing is dialled until the cooldown ends.
pub fn unavailable() -> bool {
    matches!(HEALTH.lock().state(), State::Unavailable { .. })
}

/// Something sealed under the keys of the client came back through the bound link.
pub fn link_proven() {
    HEALTH.lock().proven();
}

/// The gateway answered something the client sent with an error: whether the
/// link should now be dropped, as one that refused the client.
pub fn refused_send() -> bool {
    HEALTH.lock().refused_send()
}

pub(super) fn may_dial() -> bool {
    HEALTH.lock().may_dial(mk_uptime_ms())
}

pub(super) fn linked() {
    HEALTH.lock().linked(mk_uptime_ms());
}

pub(super) fn refused() {
    if let Some(until) = HEALTH.lock().refused(mk_uptime_ms()) {
        unavailable_until(until);
    }
}

/// The lease came back: dial again at once.
pub(super) fn network_back() {
    HEALTH.lock().network_back();
}

/// Count the loss of the bound link.
pub(super) fn lost() {
    match HEALTH.lock().lost(mk_uptime_ms()) {
        Lost::Worked => {}
        Lost::Unproven { failures } => trace::say_num(
            b"gateway link lost before it carried anything back, in a row",
            failures as u64,
        ),
        Lost::Unavailable { until } => unavailable_until(until),
    }
}

fn unavailable_until(until: i64) {
    trace::say_num(
        b"mixnet unavailable: links keep failing before they carry anything back; next try, uptime s",
        (until / 1000) as u64,
    );
}
