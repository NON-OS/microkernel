// NONOS Operating System (AGPL-3.0-or-later)
//! The HID channel and what it keeps for a later reader, each filled to its
//! bound and not past it.

use crate::apple::hid_relay::*;
use crate::hid_relay_tests::all;

#[test]
fn the_channel_and_what_is_kept_are_filled_to_the_last_byte() {
    let half = vec![0; CAPACITY / 2 - HDR];
    let mut r = Relay::default();
    r.read_by(1);
    assert!(r.push(KIND_DESCRIPTOR, 1, &half) && r.push(KIND_REPORT, 1, &half));
    assert!(!r.push(KIND_REPORT, 1, &[]), "not a header more");
    assert_eq!(all(&mut r, 2), [(KIND_DESCRIPTOR, 1, half.clone())], "kept whole");
    let mut r = Relay::default();
    r.read_by(1);
    r.push(KIND_DESCRIPTOR, 1, &[1]);
    r.push(KIND_DESCRIPTOR, 2, &half);
    assert_eq!(all(&mut r, 2).len(), 1, "a byte past what may be kept");
}
