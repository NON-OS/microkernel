// NONOS Operating System (AGPL-3.0-or-later)
//! MkAppleHidRead: one record a call, whole, to the process serving
//! driver.apple_hid0 and to no other; every refusal has its own errno and
//! leaves the record.

use super::apple_hid_read::sys_apple_hid_read as read;
use super::errnos::*;
use super::lock::RELAY;
#[cfg(not(target_arch = "aarch64"))]
use super::other_arch;
use super::user;
use crate::apple::hid_record::{record, BYTES_MAX, HDR, KIND_DESCRIPTOR, KIND_REPORT};
use crate::apple::hid_relay::Relay;

const AT: u64 = 0x4000_0000;
const OWNER: &str = "driver.apple_hid0";

/// MTP is up and has offered one report for each of `reports`.
fn relay(reports: &[&[u8]]) {
    let mut r = Relay::default();
    for bytes in reports {
        assert!(r.push(KIND_REPORT, 2, bytes));
    }
    *RELAY.lock() = Some(r);
}

#[test]
fn the_owner_takes_one_whole_record_a_call_in_order() {
    relay(&[&[1, 0, 4], &[1, 0, 0, 0]]);
    user::caller(OWNER, AT, 64);
    assert_eq!(read(AT, 64), HDR as i64 + 3);
    assert_eq!(record(&user::memory()), Some((KIND_REPORT, 2, 0, &[1, 0, 4][..])));
    assert_eq!(read(AT, 64), HDR as i64 + 4);
    assert_eq!(record(&user::memory()).map(|r| r.2), Some(1));
    assert_eq!(read(AT, 64), ERRNO_AGAIN, "nothing left to read");
}

#[test]
fn a_read_brings_what_mtp_sent_since_the_last_one() {
    relay(&[]);
    user::caller(OWNER, AT, 64);
    assert_eq!(read(AT, 64), ERRNO_AGAIN);
    super::lock::send(&[1, 0, 4]);
    assert_eq!(read(AT, 64), HDR as i64 + 3);
}

#[test]
fn a_driver_started_again_is_told_the_interfaces_first() {
    relay(&[]);
    RELAY.lock().as_mut().unwrap().push(KIND_DESCRIPTOR, 2, &[5, 1]);
    user::caller(OWNER, AT, 64);
    assert_eq!(read(AT, 64), HDR as i64 + 2);
    assert_eq!(read(AT, 64), ERRNO_AGAIN, "told once to one reader");
    user::start_again();
    super::lock::send(&[1, 0, 4]);
    user::caller(OWNER, AT, 64);
    assert_eq!(read(AT, 64), HDR as i64 + 2);
    assert_eq!(record(&user::memory()), Some((KIND_DESCRIPTOR, 2, 2, &[5, 1][..])));
    assert_eq!(read(AT, 64), ERRNO_AGAIN, "a report from before it is gone");
}

#[test]
fn any_other_caller_is_refused_and_takes_nothing() {
    relay(&[&[1, 0, 4]]);
    for other in ["", "driver.usb_hid0", "driver.apple_hid", "driver.apple_hid00", "input_router"] {
        user::caller(other, AT, 64);
        assert_eq!(read(AT, 64), ERRNO_PERM, "{other}");
        assert!(user::memory().iter().all(|&b| b == 0));
    }
    user::caller(OWNER, AT, 64);
    assert_eq!(read(AT, 64), HDR as i64 + 3);
}

#[test]
fn a_buffer_too_small_leaves_the_record() {
    relay(&[&[7; 20]]);
    user::caller(OWNER, AT, 64);
    for room in [1, HDR as u64, HDR as u64 + 19] {
        assert_eq!(read(AT, room), ERRNO_RANGE, "{room}");
    }
    assert!(user::memory().iter().all(|&b| b == 0));
    assert_eq!(read(AT, HDR as u64 + 20), HDR as i64 + 20);
}

#[test]
fn a_buffer_the_caller_may_not_write_is_refused_before_a_record_is_taken() {
    relay(&[&[1, 2]]);
    user::caller(OWNER, AT, 64);
    for (at, len) in [(0, 64), (AT, 65), (AT + 60, 10), (AT - 1, 10), (u64::MAX, 64)] {
        assert_eq!(read(at, len), ERRNO_FAULT, "{at:#x} {len}");
    }
    assert_eq!(read(AT, 64), HDR as i64 + 2);
}

#[test]
fn a_buffer_lost_during_the_call_is_a_fault_and_a_gap() {
    relay(&[&[1], &[2]]);
    user::caller(OWNER, AT, 64);
    user::unmap_before_copy();
    assert_eq!(read(AT, 64), ERRNO_FAULT);
    user::caller(OWNER, AT, 64);
    assert_eq!(read(AT, 64), HDR as i64 + 1);
    assert_eq!(record(&user::memory()).map(|r| r.2), Some(1), "the reader sees record 0 gone");
}

#[test]
fn the_longest_record_fits_and_a_larger_buffer_is_checked_no_further() {
    let long = vec![9u8; BYTES_MAX];
    relay(&[&long]);
    user::caller(OWNER, AT, HDR + usize::from(u16::MAX));
    assert_eq!(read(AT, u64::MAX), (HDR + BYTES_MAX) as i64);
    assert_eq!(record(&user::memory()).map(|r| r.3), Some(&long[..]));
}

#[test]
fn with_mtp_down_every_caller_hears_no_device() {
    *RELAY.lock() = None;
    for name in [OWNER, "app.terminal"] {
        user::caller(name, AT, 64);
        assert_eq!(read(AT, 64), ERRNO_NODEV, "{name}");
        assert_eq!(read(0, 0), ERRNO_NODEV, "{name}");
    }
    assert_eq!(crate::apple::hid_take::take(64), Err(ERRNO_NODEV), "closed after the first look");
}

#[cfg(not(target_arch = "aarch64"))]
#[test]
fn a_target_with_no_apple_machine_has_no_relay() {
    relay(&[&[1]]);
    assert!(!other_arch::apple_hid_open());
    assert_eq!(other_arch::apple_hid_take(64), Err(ERRNO_NODEV));
}
