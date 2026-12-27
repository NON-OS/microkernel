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

//! A Ryzen 5000 laptop's internal USB keyboard, which sits behind the
//! board's internal hub: bound on the virtual port driver.usb_hub0 gives it
//! below that hub, its boot report decoded by the shipping keyboard code,
//! and its Down arrow moving setup's layout list one row.

use nonos_keymap::POLICY_LAYOUTS;
use nonos_libc::{reset, INPUT_KIND_KEY_DOWN};

use crate::descriptors::HidKind;
use crate::endpoints::{ep, posted};
use crate::setup_list::{list_nav::moved, KEY_DOWN};

/// The virtual port driver.usb_hub0 numbers a device below a hub from (40
/// and up), and the slot and endpoint the keyboard came up on.
const BELOW_HUB: u8 = 40;
const SLOT: u8 = 5;
const DCI: u8 = 3;

#[test]
fn the_keyboard_behind_the_internal_hub_moves_setups_layout_list() {
    reset();
    let mut keyboard = ep(BELOW_HUB, SLOT, DCI, HidKind::Keyboard);
    keyboard.dev.feed(&[0, 0, 0x51, 0, 0, 0, 0, 0]);
    keyboard.dev.feed(&[0; 8]);
    let down = posted().into_iter().find(|&(kind, _)| kind == INPUT_KIND_KEY_DOWN);
    let (_, code) = down.expect("the Down arrow posted no key");
    assert_eq!(code, KEY_DOWN, "the Down arrow came as another key");
    let mut sel = 0u8;
    assert!(moved(&mut sel, POLICY_LAYOUTS.len() as u8, code), "setup's list took no key");
    assert_eq!(sel, 1, "the layout list did not move one row");
}
