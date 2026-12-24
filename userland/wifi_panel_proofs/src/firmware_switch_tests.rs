// NONOS Operating System (AGPL-3.0-or-later)
//! The laptop firmware's radio switch, over synthetic method values: a
//! Dell slide switch reads off at GRBT 0, a Dell button holds no position,
//! a ThinkPad reads off with WLSW bit 0 clear, and a reply that is short or
//! names no known source says nothing.

use crate::firmware_switch::{
    firmware_switch, firmware_switch_off, FirmwareSwitch, KIND_DELL, KIND_THINKPAD, REPLY_LEN,
};

fn reply(kind: u8, a: u64, b: u64) -> Vec<u8> {
    let mut r = vec![kind, 0, 0, 0, 0, 0, 0, 0];
    r.extend_from_slice(&a.to_le_bytes());
    r.extend_from_slice(&b.to_le_bytes());
    assert_eq!(r.len(), REPLY_LEN);
    r
}

fn off(kind: u8, a: u64, b: u64) -> Option<bool> {
    firmware_switch(&reply(kind, a, b)).and_then(firmware_switch_off)
}

#[test]
fn a_dell_slide_switch_reads_off_only_at_zero() {
    for kind in [0, 1] {
        assert_eq!(off(KIND_DELL, kind, 0), Some(true));
        assert_eq!(off(KIND_DELL, kind, 1), Some(false));
        assert_eq!(off(KIND_DELL, kind, 0xFF), Some(false));
    }
}

#[test]
fn a_dell_button_holds_no_position() {
    for kind in [2, 3, 4, u64::MAX] {
        assert_eq!(off(KIND_DELL, kind, 0), None, "kind {kind}");
        assert_eq!(off(KIND_DELL, kind, 1), None, "kind {kind}");
    }
}

#[test]
fn a_thinkpad_reads_off_with_bit_zero_clear() {
    assert_eq!(off(KIND_THINKPAD, 0, 0), Some(true));
    assert_eq!(off(KIND_THINKPAD, 1, 0), Some(false));
    assert_eq!(off(KIND_THINKPAD, 2, 0), Some(true), "only bit 0 is the switch");
    assert_eq!(off(KIND_THINKPAD, 3, 0), Some(false));
    assert_eq!(off(KIND_THINKPAD, 0, 1), Some(true), "the second word is not read");
}

#[test]
fn a_short_or_unknown_reply_says_nothing() {
    assert_eq!(firmware_switch(&[]), None);
    let whole = reply(KIND_DELL, 0, 0);
    for n in 0..REPLY_LEN {
        assert_eq!(firmware_switch(&whole[..n]), None, "{n} bytes");
    }
    assert_eq!(firmware_switch(&reply(0, 0, 0)), None);
    assert_eq!(firmware_switch(&reply(3, 0, 0)), None);
    assert_eq!(
        firmware_switch(&reply(KIND_DELL, 1, 0)),
        Some(FirmwareSwitch::Dell { kind: 1, reading: 0 })
    );
    assert_eq!(
        firmware_switch(&reply(KIND_THINKPAD, 1, 9)),
        Some(FirmwareSwitch::ThinkPad { reading: 1 })
    );
}
