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

//! The timeout of the target calls (core::deadline): 0 polls, u64::MAX
//! never ends, every other timeout rounds up to a whole millisecond so no
//! wait ends early, and a deadline saturates at the end of the clock.

use super::core_rule::deadline::{deadline, deadline_ns, Deadline};

#[test]
fn zero_polls_and_the_largest_timeout_never_ends() {
    assert_eq!(deadline(500, 0), Deadline::Poll(500));
    assert_eq!(deadline(500, u64::MAX), Deadline::Never);
}

#[test]
fn a_timeout_rounds_up_to_a_whole_millisecond() {
    assert_eq!(deadline(500, 1), Deadline::At(501));
    assert_eq!(deadline(500, 1_000_000), Deadline::At(501));
    assert_eq!(deadline(500, 1_000_001), Deadline::At(502));
    assert_eq!(deadline(500, 2_500_000), Deadline::At(503));
}

#[test]
fn no_wait_ends_before_the_time_asked() {
    for ns in [1, 999_999, 1_000_000, 7_654_321, u64::MAX - 1] {
        let late_enough =
            matches!(deadline(0, ns), Deadline::At(at) if at as u128 * 1_000_000 >= ns as u128);
        assert!(late_enough, "{ns}");
    }
}

#[test]
fn a_deadline_saturates_at_the_end_of_the_clock() {
    assert_eq!(deadline(u64::MAX - 1, 5_000_000), Deadline::At(u64::MAX));
    assert_eq!(deadline(u64::MAX, u64::MAX - 1), Deadline::At(u64::MAX));
}

#[test]
fn a_wait_made_late_in_a_millisecond_still_waits_its_time() {
    for now in [500_000_000u64, 500_000_001, 500_999_999] {
        for ns in [1u64, 999_999, 1_000_000, 200_000_000, 7_654_321] {
            let at = match deadline_ns(now, ns) {
                Deadline::At(at) => at as u128,
                other => panic!("{now} {ns}: {other:?}"),
            };
            let end = now as u128 + ns as u128;
            assert!(at * 1_000_000 >= end, "{now} {ns}: ends at {at} ms, before {end} ns");
            assert!(at * 1_000_000 < end + 1_000_000, "{now} {ns}: a millisecond past its time");
        }
    }
    assert_eq!(deadline_ns(500_999_999, 0), Deadline::Poll(500), "a poll answers now");
    assert_eq!(deadline_ns(7, u64::MAX), Deadline::Never);
    assert_eq!(
        deadline_ns(u64::MAX, u64::MAX - 1),
        Deadline::At(36_893_488_147_420),
        "no overflow"
    );
}

#[test]
fn a_whole_millisecond_now_keeps_the_deadline_it_had() {
    for ns in [1u64, 1_000_000, 1_000_001, 2_500_000, u64::MAX - 1] {
        assert_eq!(deadline(500, ns), deadline_ns(500_000_000, ns), "{ns}");
    }
}

/// The source of a file of the kernel.
fn kernel(path: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src").join(path),
    )
    .unwrap()
}

#[test]
fn a_call_times_out_on_the_clock_its_caller_reads() {
    let mono = kernel("syscall/microkernel/time/read.rs");
    let body = &mono[mono.find("pub fn sys_time_monotonic").expect("MMON")..];
    let body = &body[..body.find("\n}").unwrap()];
    assert!(
        body.contains("crate::time::timestamp_millis()"),
        "MMON reads the clock of the timeouts"
    );
    assert!(!body.contains("sys::clock"), "not the wall clock's own calibration");
    let wait = kernel("syscall/microkernel/capability/message.rs");
    assert!(
        wait.contains("core_deadline(crate::time::monotonic_ns(), timeout_ns)"),
        "from the nanosecond"
    );
    let calls = kernel("capabilities/calls.rs");
    assert!(
        calls.matches("crate::time::timestamp_millis()").count() >= 2,
        "and ended on the same clock"
    );
}
