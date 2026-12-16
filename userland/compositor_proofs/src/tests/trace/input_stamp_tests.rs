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

//! The counter stamp of the router on CURSOR_UPDATE (its second version): the
//! frame that shows the input says router to flip in nanoseconds beside the
//! posted-to-flip milliseconds. Router to flip starts at the router
//! receipt, so it is never end to end; the two agree within a millisecond
//! where the router takes the input at once. Both come from one
//! counter, the uptime milliseconds of the kernel being that counter at the
//! the rate of clock page rounded down. The router takes the input at or after
//! the kernel posted it, so the nanoseconds are never more than a
//! millisecond past the milliseconds, and never short of them by more than
//! a millisecond plus the wait of the router.

use crate::frame_pacer::trace::line::{input, input_ns, ns};
use crate::tests::requests::rng::Rng;

/// The uptime milliseconds of the kernel at counter value `c`, rate `hz`.
fn ms_at(c: u64, hz: u64) -> u64 {
    (c as u128 * 1000 / hz as u128) as u64
}

#[test]
fn the_input_line_says_both_spans() {
    let line = input(7, 12, Some(11_500_000));
    assert_eq!(line, "[FTRACE] # input frame=7 posted_to_flip_ms=12 router_to_flip_ns=11500000\n");
}

#[test]
fn nanoseconds_and_milliseconds_agree_within_a_millisecond() {
    let mut r = Rng::new(0x0053_5441_4D50);
    for hz in [1_000_000_000u64, 2_400_000_000, 3_187_654_321] {
        let per_ms = hz / 1000;
        for _ in 0..20_000 {
            let posted = r.word() as u64 * 4096;
            let wait = r.range(0, 3) as u64 * per_ms / 2;
            let taken = posted + wait;
            let flipped = taken + r.range(0, 40_000_000) as u64;
            let span_ns = ns(flipped - taken, per_ms) as i128;
            let span_ms = (ms_at(flipped, hz) - ms_at(posted, hz)) as i128 * 1_000_000;
            let waited = ns(wait, per_ms) as i128;
            assert!(span_ns <= span_ms + 1_000_000, "ns past ms by more than 1 ms at {hz}");
            assert!(span_ms <= span_ns + waited + 1_000_000, "ms past ns + wait by more than 1 ms");
        }
    }
}

/// The fields of the third version come after those of the router, each only where
/// given: a reader of the first two finds them where they were.
#[test]
fn the_kernel_post_and_the_router_wait_follow_the_router_span() {
    let all = input_ns(7, 12, Some(11_500_000), (Some(12_250_000), Some(750_000)));
    let want = "[FTRACE] # input frame=7 posted_to_flip_ms=12 router_to_flip_ns=11500000 \
                kernel_to_flip_ns=12250000 router_wait_ns=750000\n";
    assert_eq!(all, want);
    assert_eq!(input_ns(7, 12, Some(11_500_000), (None, None)), input(7, 12, Some(11_500_000)));
    let no_router = input_ns(7, 12, None, (Some(12_250_000), None));
    assert_eq!(
        no_router,
        "[FTRACE] # input frame=7 posted_to_flip_ms=12 kernel_to_flip_ns=12250000\n"
    );
}
