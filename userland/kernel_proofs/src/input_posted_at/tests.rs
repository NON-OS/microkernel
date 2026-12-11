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

use super::posted_at::posted_ns;

/// A 3 GHz counter, as the clock page gives it.
const HZ: u64 = 3_000_000_000;

#[test]
fn an_event_is_dated_in_nanoseconds_on_the_uptime_clock() {
    assert_eq!(posted_ns(0, HZ, 0), 0, "at boot");
    assert_eq!(posted_ns(3, HZ, 0), 1, "a nanosecond is three ticks");
    assert_eq!(posted_ns(HZ / 1000 * 400, HZ, 400), 400_000_000, "a double click's whole window");
    let (a, b) = (posted_ns(HZ * 10, HZ, 10_000), posted_ns(HZ * 10 + HZ / 1000 * 310, HZ, 10_310));
    assert_eq!((b - a) / 1_000_000, 310, "two presses 310 ms apart read 310 ms apart");
}

#[test]
fn the_date_is_the_clock_page_read_to_the_nanosecond() {
    // User code reads (counter - boot count) at the rate of the page; the
    // kernel dates with the same two, so the two agree but for rounding
    // down, which both do.
    for (ticks, hz) in
        [(7u64, 1_000_000_000u64), (123_456_789, 2_400_000_000), (u64::MAX / 2, 3_600_000_000)]
    {
        let page = (ticks as u128 * 1_000_000_000 / hz as u128) as u64;
        assert_eq!(posted_ns(ticks, hz, 0), page, "{ticks} ticks at {hz} Hz");
        let ms = (ticks as u128 * 1000 / hz as u128) as u64;
        assert_eq!(
            posted_ns(ticks, hz, 0) / 1_000_000,
            ms,
            "the same millisecond mk_uptime_ms reads"
        );
    }
}

#[test]
fn with_no_rate_the_date_is_the_millisecond_since_boot() {
    assert_eq!(posted_ns(12_345, 0, 0), 0, "at boot");
    assert_eq!(posted_ns(12_345, 0, 1), 1_000_000, "ticks ignored");
    assert_eq!(posted_ns(0, 0, 400), 400_000_000);
}

#[test]
fn a_later_post_is_never_dated_earlier() {
    let mut last = 0;
    for t in (0..u64::MAX - (1 << 50)).step_by(1 << 50).chain([u64::MAX - 1, u64::MAX]) {
        let ns = posted_ns(t, HZ, 0);
        assert!(ns >= last, "{t} ticks");
        last = ns;
    }
    let mut last = 0;
    for ms in (0..u64::MAX / 1_000_000 + 4).step_by(1 << 40).chain([u64::MAX - 1, u64::MAX]) {
        let ns = posted_ns(0, 0, ms);
        assert!(ns >= last, "{ms} ms");
        last = ns;
    }
}

#[test]
fn a_time_past_the_last_nanosecond_saturates_and_does_not_wrap() {
    let edge = u64::MAX / 1_000_000;
    assert_eq!(posted_ns(0, 0, edge), edge * 1_000_000);
    assert_eq!(posted_ns(0, 0, edge + 1), u64::MAX);
    assert_eq!(posted_ns(u64::MAX, 1, 0), u64::MAX, "a slow counter far past the last nanosecond");
}
