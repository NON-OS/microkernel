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

//! A boot keyboard that STALLs SET_PROTOCOL(boot) stays in report protocol,
//! where its reports may start with a report ID. Read in the boot layout,
//! that ID byte was taken for the modifier keys: report ID 1 held Left Ctrl
//! down under every key. It is read through its report descriptor instead,
//! and left unbound when that names nothing this driver reads.

use super::vectors::GAMEPAD;
use super::vectors_more::UPS;
use crate::config_blob::keyboard;
use crate::descriptors::{hid_bindings, HidBinding, HidKind};
use crate::hid::Device;
use crate::orchestrator::device_for::device_for;
use crate::xhci::report_desc::{serve, stall_boot_protocol};
use nonos_libc::{reset, take_posted, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_KEY_DOWN};

/// A keyboard under report ID 1: eight modifier bits, six key slots.
const ID_KEYBOARD: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x85, 0x01, 0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00,
    0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x95, 0x06, 0x75, 0x08, 0x25, 0x65, 0x19, 0x00,
    0x29, 0x65, 0x81, 0x00, 0xc0,
];

fn boot_keyboard(report_len: usize) -> HidBinding {
    let b = hid_bindings(&keyboard(0).build()).expect("well formed")[0];
    HidBinding { report_len: report_len as u16, ..b }
}

#[test]
fn a_keyboard_refusing_boot_protocol_is_read_by_its_report_descriptor() {
    reset();
    serve(ID_KEYBOARD);
    stall_boot_protocol();
    let Some((bound, mut dev)) = device_for(7, 1, boot_keyboard(ID_KEYBOARD.len())) else {
        panic!("not bound");
    };
    assert_eq!(bound.kind, HidKind::Report);
    // Report ID 1, no modifier, A: in the boot layout, Ctrl+A.
    dev.feed(&[0x01, 0x00, 0x04, 0, 0, 0, 0, 0]);
    let flags: Vec<(u32, u16)> = take_posted().iter().map(|e| (e.code, e.flags)).collect();
    assert_eq!(flags, vec![(u32::from(b'a'), 0)], "no Ctrl from the report ID");
    assert!(matches!(dev, Device::Report(_)));
}

/// A keyboard in report protocol as receivers and laptop keyboards send it:
/// report ID 1, modifiers, the reserved byte, the five LEDs out, and six key
/// slots of 0 to 255. Its input report is nine bytes, ID first.
const ID_KEYBOARD_RESERVED: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x85, 0x01, 0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00,
    0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x95, 0x01, 0x75, 0x08, 0x81, 0x01, 0x95, 0x05,
    0x75, 0x01, 0x05, 0x08, 0x19, 0x01, 0x29, 0x05, 0x91, 0x02, 0x95, 0x01, 0x75, 0x03, 0x91, 0x01,
    0x95, 0x06, 0x75, 0x08, 0x15, 0x00, 0x26, 0xff, 0x00, 0x05, 0x07, 0x19, 0x00, 0x2a, 0xff, 0x00,
    0x81, 0x00, 0xc0,
];

#[test]
fn a_keyboard_of_nine_byte_reports_refusing_boot_protocol_is_bound_and_read() {
    reset();
    serve(ID_KEYBOARD_RESERVED);
    stall_boot_protocol();
    let binding = HidBinding { max_packet_size: 16, ..boot_keyboard(ID_KEYBOARD_RESERVED.len()) };
    let Some((bound, mut dev)) = device_for(7, 1, binding) else {
        panic!("a keyboard whose report is nine bytes was left unbound");
    };
    assert_eq!(bound.kind, HidKind::Report);
    // Report ID 1, no modifier, the reserved byte, then A.
    dev.feed(&[0x01, 0x00, 0x00, 0x04, 0, 0, 0, 0, 0]);
    let codes: Vec<(u32, u16)> = take_posted().iter().map(|e| (e.code, e.flags)).collect();
    assert_eq!(codes, vec![(u32::from(b'a'), 0)]);
}

#[test]
fn a_keyboard_refusing_boot_protocol_with_no_layout_is_left_unbound() {
    serve(UPS);
    stall_boot_protocol();
    assert!(device_for(7, 1, boot_keyboard(UPS.len())).is_none());
}

#[test]
fn a_boot_interface_refusing_boot_protocol_that_lays_out_a_gamepad_is_a_pad() {
    serve(GAMEPAD);
    stall_boot_protocol();
    let (bound, dev) = device_for(7, 1, boot_keyboard(GAMEPAD.len())).expect("a pad");
    assert_eq!(bound.kind, HidKind::Gamepad);
    assert!(matches!(dev, Device::Pad(_)));
}

/// A combined receiver's second interface as cheap keyboard-and-mouse sets
/// lay it: keyboard under report ID 1 (modifiers, reserved byte, LEDs out,
/// six keys of 0 to 255: nine bytes in), a mouse under ID 2 (five buttons,
/// 16-bit X and Y, a wheel: seven bytes) and consumer keys under ID 3.
const COMBO_RECEIVER: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x85, 0x01, 0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00,
    0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x95, 0x01, 0x75, 0x08, 0x81, 0x01, 0x95, 0x05,
    0x75, 0x01, 0x05, 0x08, 0x19, 0x01, 0x29, 0x05, 0x91, 0x02, 0x95, 0x01, 0x75, 0x03, 0x91, 0x01,
    0x95, 0x06, 0x75, 0x08, 0x15, 0x00, 0x26, 0xff, 0x00, 0x05, 0x07, 0x19, 0x00, 0x2a, 0xff, 0x00,
    0x81, 0x00, 0xc0, 0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x85, 0x02, 0x09, 0x01, 0xa1, 0x00, 0x05,
    0x09, 0x19, 0x01, 0x29, 0x05, 0x15, 0x00, 0x25, 0x01, 0x95, 0x05, 0x75, 0x01, 0x81, 0x02, 0x95,
    0x01, 0x75, 0x03, 0x81, 0x01, 0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x16, 0x01, 0x80, 0x26, 0xff,
    0x7f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x06, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95,
    0x01, 0x81, 0x06, 0xc0, 0xc0, 0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x03, 0x15, 0x00, 0x26,
    0xff, 0x03, 0x19, 0x00, 0x2a, 0xff, 0x03, 0x75, 0x10, 0x95, 0x01, 0x81, 0x00, 0xc0,
];

#[test]
fn a_combined_receivers_keyboard_and_mouse_both_reach_the_system() {
    reset();
    serve(COMBO_RECEIVER);
    let report = hid_bindings(&crate::report::binds::one_interface(16)).expect("well formed")[0];
    let binding = HidBinding { report_len: COMBO_RECEIVER.len() as u16, ..report };
    let Some((bound, mut dev)) = device_for(7, 1, binding) else {
        panic!("a receiver whose keyboard report is nine bytes was left unbound");
    };
    assert_eq!(bound.kind, HidKind::Report);
    let _ = take_posted();
    // Keyboard: report ID 1, no modifier, the reserved byte, then A.
    dev.feed(&[0x01, 0x00, 0x00, 0x04, 0, 0, 0, 0, 0]);
    let keys: Vec<(u16, u32)> = take_posted().iter().map(|e| (e.kind, e.code)).collect();
    assert_eq!(keys, vec![(INPUT_KIND_KEY_DOWN, u32::from(b'a'))]);
    // Mouse: report ID 2, the left button, five right, three up, no wheel.
    dev.feed(&[0x02, 0x01, 0x05, 0x00, 0xFD, 0xFF, 0x00]);
    let pointer = take_posted();
    assert!(pointer.iter().any(|e| e.kind == INPUT_KIND_BUTTON_DOWN), "{pointer:?}");
    assert!(pointer.iter().all(|e| e.kind != INPUT_KIND_KEY_DOWN), "no key from the mouse");
}
