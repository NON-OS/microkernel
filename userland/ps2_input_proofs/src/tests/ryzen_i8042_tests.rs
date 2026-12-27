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

//! The i8042 of a Ryzen laptop, an embedded controller's emulation, in the
//! three ways those are known to differ, each brought up by the shipping
//! setup and typed on through the serve loop's pump.
//!
//! - Firmware names its keyboard by a vendor id, not PNP0303. The driver
//!   reads no ACPI id: it finds the keyboard by the record the kernel makes
//!   for the i8042's ports on every x86 machine (platform.rs in the broker)
//!   and by the controller answering there.
//! - The controller answers late after a reset, its configuration byte past
//!   the wait for a reply, or the keyboard's self test past the wait for
//!   one. A late byte must not be taken for another reply or for a key.
//! - Its keyboard port test says the port is off. The driver runs neither
//!   the controller's self test nor the port test, so no such result turns
//!   the keyboard off; the port firmware left disabled is enabled.

use nonos_libc::{present, take_events, InputEvent, INPUT_KIND_KEY_DOWN};

use super::controller::{Keyboard, MouseKind, CONFIG_KBD_DISABLE};
use super::serving::A_MAKE;
use super::shared::{machine, Handle, AUX, KBD};
use crate::constants::{CONFIG_IRQ1, CONFIG_XLATE};
use crate::server::context::Context;
use crate::server::pump::pump;
use crate::setup::run;

/// The controller's own tests: its self test and the keyboard port test.
const CTL_SELF_TEST: u8 = 0xAA;
const CTL_KBD_TEST: u8 = 0xAB;
/// Status reads before a busy controller answers a read of its
/// configuration, past the half second a reply is otherwise waited for.
const LATE: u32 = 700;

/// Bring the machine up as the driver does, run the serve loop a while for
/// anything left behind, then press A; what each step posted.
fn brought_up_and_typed(ctl: &Handle) -> (Context, Vec<InputEvent>, Vec<InputEvent>) {
    present(&[KBD, AUX]);
    let mut ctx = Context::new(run().expect("the keyboard came up"));
    for _ in 0..4_000 {
        pump(&mut ctx, &mut 0);
    }
    let stray = take_events();
    ctl.borrow_mut().output.push_back((A_MAKE, false));
    pump(&mut ctx, &mut 0);
    (ctx, stray, take_events())
}

fn just_a(events: &[InputEvent]) -> bool {
    matches!(events, [e] if e.kind == INPUT_KIND_KEY_DOWN && e.code == u32::from(b'a'))
}

#[test]
fn a_keyboard_firmware_names_by_a_vendor_id_is_found_by_its_ports() {
    let (ctl, _port) = machine(Keyboard::PROMPT, MouseKind::Absent);
    let (_ctx, stray, typed) = brought_up_and_typed(&ctl);
    assert!(stray.is_empty(), "{stray:?}");
    assert!(just_a(&typed), "{typed:?}");
}

#[test]
fn a_controller_that_answers_late_after_reset_leaves_no_byte_behind() {
    let (ctl, _port) = machine(Keyboard::MF2, MouseKind::Present { wheel: false });
    ctl.borrow_mut().config_late = LATE;
    let (ctx, stray, typed) = brought_up_and_typed(&ctl);
    let config = ctl.borrow().config;
    assert_eq!(config & (CONFIG_IRQ1 | CONFIG_XLATE), CONFIG_IRQ1 | CONFIG_XLATE, "{config:#x}");
    assert!(ctx.driver.mouse_enabled, "the late byte cost the pointer");
    assert!(stray.is_empty(), "a late byte was posted as a key: {stray:?}");
    assert!(just_a(&typed), "A typed as another key: {typed:?}");
}

#[test]
fn a_keyboard_whose_self_test_comes_late_still_types() {
    let late = Keyboard { bat: 3_000, ..Keyboard::WEDGED };
    let (ctl, _port) = machine(late, MouseKind::Absent);
    let (_ctx, stray, typed) = brought_up_and_typed(&ctl);
    assert!(stray.is_empty(), "{stray:?}");
    assert!(just_a(&typed), "{typed:?}");
}

#[test]
fn a_port_its_test_would_call_off_is_driven_and_never_tested() {
    let (ctl, _port) = machine(Keyboard::PROMPT, MouseKind::Absent);
    assert_ne!(ctl.borrow().config & CONFIG_KBD_DISABLE, 0, "firmware left the port off");
    let (_ctx, _stray, typed) = brought_up_and_typed(&ctl);
    let commands = ctl.borrow().commands();
    assert!(
        !commands.contains(&CTL_SELF_TEST) && !commands.contains(&CTL_KBD_TEST),
        "{commands:02X?}"
    );
    assert_eq!(ctl.borrow().config & CONFIG_KBD_DISABLE, 0);
    assert!(just_a(&typed), "{typed:?}");
}
