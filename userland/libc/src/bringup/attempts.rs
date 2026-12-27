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

//! The tries of `bring_up` (run.rs), over a clock and a sleep it is given so
//! it is proven on the host. The budget runs from the end of the first
//! attempt: one that itself waited the budget out on a slow device (a disk
//! spinning up, say) is still tried again rather than given up at once.

use super::deadline::retry_after;
use super::schedule::delay_after;

/// Try `attempt` until it succeeds or the budget since the first one ended is
/// spent, sleeping with `sleep` the schedule's delays between; `now` reads
/// the clock in milliseconds. The last reason when it gives up.
pub fn attempts<T>(
    mut attempt: impl FnMut() -> Result<T, &'static str>,
    mut now: impl FnMut() -> u64,
    mut sleep: impl FnMut(u64),
) -> Result<T, &'static str> {
    let mut first_ended: Option<u64> = None;
    let mut done = 0u32;
    loop {
        let err = match attempt() {
            Ok(v) => return Ok(v),
            Err(e) => e,
        };
        done = done.saturating_add(1);
        let at = now();
        let from = *first_ended.get_or_insert(at);
        match retry_after(at.saturating_sub(from), delay_after(done)) {
            Some(ms) => sleep(ms),
            None => return Err(err),
        }
    }
}
