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

//! The time the request being served has left. The runner gives each
//! request `REQUEST_WAITS_MS` (server/runner.rs), and the waits on its path,
//! for a bulk or control transfer, a command and the events of an abort,
//! each wait no longer than is left of it: a controller that answers
//! nothing then costs the request its share, not a sum of whole timeouts,
//! and the request is answered before its caller stops waiting. The abort
//! of a command keeps its own time (rings/command/abort.rs): one cut short
//! would leave the ring taken for wedged and the controller for dead.

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_libc::Deadline;

use crate::rings::command::ABORT_TIMEOUT_MS;
use crate::server::late_line::CALLER_WAIT_MS;

/// The time a reply is given to reach its caller once the request ends.
pub const REPLY_MS: u64 = 1_000;
/// What the sum of a request's waits, one abort and its reply leaves of
/// its caller's wait, so the answer comes before the caller stops waiting
/// with time to spare, not at the same moment.
pub const SPARE_MS: u64 = 1_000;

/// What a request may spend in its waits: the caller's wait, less one
/// abort's time, the reply's and the spare.
pub const REQUEST_WAITS_MS: u64 = CALLER_WAIT_MS - ABORT_TIMEOUT_MS - REPLY_MS - SPARE_MS;

const _: () = assert!(REQUEST_WAITS_MS + ABORT_TIMEOUT_MS + REPLY_MS < CALLER_WAIT_MS);

/// Milliseconds since boot by which the waits of the request being served
/// end; 0 while none is served.
static WAITS_END: AtomicU64 = AtomicU64::new(0);

/// A request came at `now_ms`.
pub fn begin(now_ms: u64) {
    WAITS_END.store(now_ms.saturating_add(REQUEST_WAITS_MS).max(1), Ordering::Relaxed);
}

/// The request was answered.
pub fn end() {
    WAITS_END.store(0, Ordering::Relaxed);
}

/// A wait of `ms` at `now_ms`, held to `end`, the end of its request's
/// waits, 0 for none.
pub const fn held(ms: u64, end: u64, now_ms: u64) -> u64 {
    if end == 0 {
        return ms;
    }
    let left = end.saturating_sub(now_ms);
    if left < ms {
        left
    } else {
        ms
    }
}

/// The deadline of a wait of `ms` on the path of the request being served.
pub fn after_ms(ms: u64) -> Deadline {
    let now = u64::try_from(nonos_libc::mk_uptime_ms()).unwrap_or(0);
    Deadline::after_ms(held(ms, WAITS_END.load(Ordering::Relaxed), now))
}
