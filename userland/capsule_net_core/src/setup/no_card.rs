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
//! Saying on the log when no network card started (card_wait.rs says when).

use nonos_libc::slice::bytes::debug_line;
use nonos_libc::slice::service::service_lookup_into;
use spin::Mutex;

use super::candidates::{candidate, count};
use super::card_wait::{any_started, CardWait};
use crate::device::mac::read_mac;

static WAIT: Mutex<CardWait> = Mutex::new(CardWait::new());

const LINE: &[u8] = b"[NET-CORE] no network card started: no wired or Wi-Fi driver has run \
for 60 s, and there is no network until one does\n";

/// Whether any card the stack may bind has started (card_wait.rs).
fn any_card() -> bool {
    let port_of = |name: &str| {
        let mut port = 0u32;
        let found = service_lookup_into(name.as_ref(), Some(&mut port), None) == 0;
        found.then_some(port)
    };
    any_started((0..count()).map(candidate), port_of, |port| read_mac(port).is_some())
}

/// Whether there is no card NØNOS can start, as the last check found it.
pub fn no_card(now_ms: i64) -> bool {
    WAIT.lock().no_card(now_ms)
}

pub fn check(now_ms: i64) {
    if WAIT.lock().observe(now_ms, any_card()) {
        debug_line(LINE);
    }
}
