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

//! `sleep_ms` parks until the uptime clock passes a deadline; `log` writes one
//! debug line.

use nonos_libc::{mk_idle_ms, mk_uptime_ms, slice::bytes::debug_line};

/// Park for `ms`. The idle wait takes the capsule off the run queue for the
/// whole of it; yielding until the deadline kept it runnable, and a core
/// busy, through every wait between syncs. Uptime, which a sync does not
/// move, sets the deadline; a wait that ends early waits out the rest.
pub fn sleep_ms(ms: u64) {
    let deadline = mk_uptime_ms().saturating_add(ms as i64);
    loop {
        let left = deadline.saturating_sub(mk_uptime_ms());
        if left <= 0 {
            return;
        }
        mk_idle_ms(left as u64);
    }
}

pub fn log(msg: &str) {
    debug_line(msg.as_bytes());
}
