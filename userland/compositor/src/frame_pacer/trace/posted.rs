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
//! The line under a frame that showed input (line::input_ns). Milliseconds
//! from the post to the flip on the uptime clock, always. Where the
//! counter is the clock of the trace: nanoseconds from the router taking the
//! input, and, as the clock page gives the counter on the uptime clock the
//! kernel dates input on, from the post of the kernel, and the router wait
//! between the two. A stamp of 0 is one not given, and says nothing.

use alloc::string::String;

use super::clock::{self, Source};
use super::line;

/// The post a frame answers: uptime ms (32 bits), the counter of the router on
/// taking it, and the date of the kernel in ns.
pub type Posted = (u32, u64, u64);

/// The input line of frame `frame`, flipped at `now` on `src`.
pub fn input_line(
    frame: u32,
    now: u64,
    (src, per_ms): (Source, u64),
    (ms, ticks, posted_ns): Posted,
) -> String {
    let after = (clock::millis() as u32).wrapping_sub(ms);
    if src != Source::Tsc {
        return line::input(frame, after, None);
    }
    let router = (ticks != 0).then(|| line::ns(now.saturating_sub(ticks), per_ms));
    let on_clock = |count: u64| nonos_libc::time::counter_ns(count).filter(|_| posted_ns != 0);
    let kernel = on_clock(now).map(|n| n.saturating_sub(posted_ns));
    let wait = on_clock(ticks).filter(|_| ticks != 0).map(|n| n.saturating_sub(posted_ns));
    line::input_ns(frame, after, router, (kernel, wait))
}
