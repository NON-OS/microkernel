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

//! What Fn makes of a key is the business of the Apple driver alone. A
//! keyboard on I2C may say a usage on the same vendor page, and its F keys
//! stay F keys, with that bit up and down.

use nonos_i2cmodel::HidOverI2c;
use nonos_libc::{take_events, INPUT_KIND_KEY_DOWN};
use nonos_policy_client::choose_layout;

use super::fixture::{of_kind, rig_with, HID_DESC_REG, PAD};
use crate::input::poll;
use crate::setup;

const KEYBOARD: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x85, 0x01, // a keyboard, report 1
    0x05, 0x07, 0x19, 0xE0, 0x29, 0xE7, 0x15, 0x00, 0x25, 0x01, // the modifiers,
    0x75, 0x01, 0x95, 0x08, 0x81, 0x02, // a bit each
    0x19, 0x00, 0x29, 0xFF, 0x26, 0xFF, 0x00, 0x95, 0x06, 0x75, 0x08, 0x81, 0x00, // six slots
    0x06, 0x00, 0xFF, 0x09, 0x03, 0x95, 0x01, 0x75, 0x08, 0x81, 0x02, 0xC0, // usage 3, vendor
];

#[test]
fn the_f_keys_of_a_keyboard_with_a_vendor_usage_3_stay_f_keys() {
    choose_layout(None);
    let device = HidOverI2c::new(PAD, KEYBOARD.to_vec(), 2 + 9, 0x04F3, 0x0001);
    let r = rig_with(device, Some((PAD, HID_DESC_REG)));
    let mut state = setup::run().expect("setup");
    let keys = state.keys.as_ref().expect("a keyboard");
    assert!(keys.layout.keys.is_some_and(|k| k.function.is_some()), "the usage is read");
    take_events();
    for vendor in [0, 1] {
        for (key, code) in [(0x43, 0x110a), (0x44, 0x110b), (0x45, 0x110c)] {
            for report in [[1, 0, key, 0, 0, 0, 0, 0, vendor], [1, 0, 0, 0, 0, 0, 0, 0, vendor]] {
                r.pad.lock().push_input(&report);
                poll(&mut state);
            }
            let downs: Vec<_> =
                of_kind(&take_events(), INPUT_KIND_KEY_DOWN).iter().map(|e| e.code).collect();
            assert_eq!(downs, [code], "vendor byte {vendor}");
        }
    }
}
