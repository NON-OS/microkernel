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
//! How long an idle loop may sleep while it waits, cold, for its next
//! directory sweep. Kept free of the capsule so the host proofs run it.
//!
//! Cold, nothing happens until the sweep falls due: there is no consensus,
//! so no link, no circuit and no stream, and the sweep waits out its own
//! backoff (`cold_wait`). Waking every `IDLE_MS` to find that cost five
//! wakeups a second on a boot with no network. The sweep keeps its time; only
//! the looks before it go.

/// The longest a cold loop sleeps at once, so the status report and the
/// reaper still run about as often as before.
pub const COLD_MAX_MS: u64 = 5_000;

/// The wait for a loop that would otherwise wait `idle_ms`: when `cold` (no
/// consensus and nothing in flight), until the sweep due at `retry_after_s`
/// and at most `COLD_MAX_MS`; otherwise `idle_ms`. `now_ms` is uptime in
/// milliseconds, so the loop wakes as the sweep's second begins, not after.
pub fn wait(cold: bool, now_ms: u64, retry_after_s: u64, idle_ms: u64) -> u64 {
    let due_ms = retry_after_s.saturating_mul(1000);
    if !cold || due_ms <= now_ms {
        return idle_ms;
    }
    (due_ms - now_ms).clamp(idle_ms, COLD_MAX_MS)
}
