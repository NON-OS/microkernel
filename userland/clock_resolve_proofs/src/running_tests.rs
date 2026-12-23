// NONOS Operating System (AGPL-3.0-or-later)
//! The date of a machine whose hardware clock the firmware kept: the
//! running clock answers once it was anchored, and never before.

use crate::running::running_seconds;

const CIVIL: &str = include_str!("../../../src/arch/wall_clock.rs");
const TIME: &str = include_str!("../../../src/sys/clock/core/time.rs");

#[test]
fn an_anchored_clock_gives_whole_seconds() {
    assert_eq!(running_seconds(1_798_000_000_000, 1_798_000_061_999), Some(1_798_000_061));
}

#[test]
fn a_clock_that_was_never_set_gives_no_date() {
    assert_eq!(running_seconds(0, 61_999), None, "uptime is no date");
    assert_eq!(running_seconds(1_798_000_000_000, 61_999), None, "uptime past an anchor");
}

#[test]
fn the_hardware_clock_is_asked_first() {
    let body = CIVIL.split("fn civil_time()").nth(1).unwrap();
    let hardware = body.find("= unix_timestamp()").unwrap();
    let running = body.find("seconds.or_else(crate::sys::clock::running_unix_seconds)").unwrap();
    assert!(hardware < running);
}

/// A certificate is read against this date, so the holder of `TimeSet` must
/// not move it.
#[test]
fn the_correction_of_the_time_client_does_not_move_the_date() {
    let body = TIME.split("fn running_unix_seconds()").nth(1).unwrap();
    assert!(body.contains("running_seconds(boot, base_unix_ms())"));
    let base = TIME.split("pub fn base_unix_ms()").nth(1).unwrap().split("pub fn").next().unwrap();
    assert!(!base.contains("NTP_OFFSET_MS"));
}
