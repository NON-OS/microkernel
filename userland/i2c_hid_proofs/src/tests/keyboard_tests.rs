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

//! An I2C keyboard where a pad was looked for: its descriptor says what it
//! is, and it is driven through the code every keyboard here shares. Its
//! keys are posted under the layout the store holds and the Caps Lock it
//! toggled, a held key repeats, a reset lets go of what it held, and no
//! report of it is ever read as pointer input.

use nonos_i2cmodel::{Command, HidOverI2c};
use nonos_libc::{take_events, InputEvent, INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};
use nonos_policy_client::choose_layout;

use super::descs::{CTRL_A, KEYBOARD, KEYBOARD_LEDS};
use super::fixture::{of_kind, rig_with, HID_DESC_REG, PAD};
use super::wired::wired;
use crate::drive::pass;
use crate::input::poll;
use crate::setup;
use crate::state::State;

const UP: [u8; 9] = [1, 0, 0, 0, 0, 0, 0, 0, 0];

fn key(usage: u8) -> [u8; 9] {
    [1, 0, 0, usage, 0, 0, 0, 0, 0]
}

fn keyboard() -> HidOverI2c {
    HidOverI2c::new(PAD, KEYBOARD.to_vec(), 2 + CTRL_A.len() as u16, 0x04F3, 0x0001)
}

fn bound() -> (super::fixture::Rig, State) {
    choose_layout(None);
    let r = rig_with(keyboard(), Some((PAD, HID_DESC_REG)));
    let state = setup::run().expect("setup");
    take_events();
    (r, state)
}

fn downs(events: &[InputEvent]) -> Vec<u32> {
    of_kind(events, INPUT_KIND_KEY_DOWN).iter().map(|e| e.code).collect()
}

fn not_keys(events: &[InputEvent]) -> Vec<InputEvent> {
    let keys = [INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP];
    events.iter().copied().filter(|e| !keys.contains(&e.kind)).collect()
}

#[test]
fn a_keyboard_is_bound_awake_and_its_keys_are_posted() {
    let (r, mut state) = bound();
    assert!(state.found() && state.keys.is_some(), "the keyboard was not driven");
    let cmds = r.pad.lock().take_commands();
    assert!(!cmds.contains(&Command::SetPower { sleep: true }), "put to sleep: {cmds:?}");
    for report in [key(0x04), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    let events = take_events();
    assert_eq!(downs(&events), [u32::from(b'a')]);
    assert_eq!(of_kind(&events, INPUT_KIND_KEY_UP).len(), 1, "the A never came up");
}

#[test]
fn a_keyboards_keys_never_click_or_move_the_pointer() {
    let (r, mut state) = bound();
    for _ in 0..4 {
        r.pad.lock().push_input(&CTRL_A);
        poll(&mut state);
    }
    r.pad.lock().push_input(&UP);
    poll(&mut state);
    let events = take_events();
    assert!(!downs(&events).is_empty(), "Ctrl+A posted no key");
    assert!(not_keys(&events).is_empty(), "a key report was posted as {events:?}");
}

#[test]
fn the_keys_follow_the_layout_the_store_holds() {
    let (r, mut state) = bound();
    choose_layout(Some(3));
    for report in [key(0x1C), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    assert_eq!(downs(&take_events()), [u32::from(b'z')], "German puts Z where Y is");
    choose_layout(None);
}

#[test]
fn caps_lock_on_the_i2c_keyboard_turns_letters_up() {
    let (r, mut state) = bound();
    for report in [key(0x39), UP, key(0x04), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    assert_eq!(downs(&take_events()).last(), Some(&u32::from(b'A')));
}

#[test]
fn a_held_key_repeats_though_the_keyboard_says_it_once() {
    let (r, mut state) = bound();
    r.pad.lock().push_input(&key(0x04));
    pass(&mut state, 1_000);
    (1..200).for_each(|t| pass(&mut state, 1_000 + t * 10));
    assert!(downs(&take_events()).len() > 2, "the held A did not repeat");
}

#[test]
fn a_reset_of_the_keyboard_lets_go_of_the_key_it_held() {
    choose_layout(None);
    let w = wired(keyboard());
    let mut s = setup::run().expect("setup");
    w.pad.lock().push_input(&key(0x04));
    pass(&mut s, 1_000);
    take_events();
    w.held.set(true);
    pass(&mut s, 1_020);
    w.held.set(false);
    assert_eq!(of_kind(&take_events(), INPUT_KIND_KEY_UP).len(), 1, "the A stayed down");
}

#[test]
fn a_short_or_foreign_key_report_posts_nothing() {
    let (r, mut state) = bound();
    for report in [&[1u8, 0, 0][..], &[9, 0, 0, 4, 0, 0, 0, 0, 0], &[]] {
        r.pad.lock().push_input(report);
        poll(&mut state);
    }
    assert!(take_events().is_empty(), "a report too short or of another id was posted");
}

/// Hostile descriptors and reports through the keys path: whatever the
/// device sends, nothing panics, and a report posts at most what one
/// report of six keys and eight modifiers can say.
#[test]
fn hostile_descriptors_and_reports_through_the_keys_path_stay_bounded() {
    use super::hostile_gen::hostile_descriptor;
    use super::rng::Rng;
    use crate::keys::Interface;
    let mut rng = Rng::seeded(0x6b65_7973);
    let mut driven = 0;
    for _ in 0..3_000 {
        let desc = hostile_descriptor(&mut rng);
        let Some(mut keys) = Interface::new(&desc) else { continue };
        driven += 1;
        let light = keys.light_report().map(|(_, n)| n);
        assert!(light.is_none_or(|n| (1..=8).contains(&n)), "a light report of {light:?} bytes");
        for _ in 0..8 {
            let len = rng.below(80);
            let _ = keys.feed(&rng.bytes(len));
            assert!(take_events().len() <= 2 * (6 + 8), "one report posted past its fields");
        }
        keys.release_all();
        take_events();
    }
    assert!(driven > 0, "no hostile descriptor reached the keys path");
}

/// A keyboard whose keys come as a bitmap, a bit for each of 104 keys:
/// this system reads keys as slots, so it is found and cannot be driven.
const BITMAP_KEYBOARD: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x05, 0x07, 0x19, 0xE0, 0x29, 0xE7, 0x15, 0x00, 0x25, 0x01,
    0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x19, 0x00, 0x29, 0x67, 0x95, 0x68, 0x81, 0x02, 0xC0,
];

#[test]
fn a_keyboard_whose_keys_cannot_be_read_is_kept_to_be_told_of() {
    choose_layout(None);
    let device = HidOverI2c::new(PAD, BITMAP_KEYBOARD.to_vec(), 2 + 14, 0x04F3, 0x0002);
    let _r = rig_with(device, Some((PAD, HID_DESC_REG)));
    let state = setup::run().expect("setup");
    assert!(!state.found() && state.keys.is_none(), "a bitmap keyboard was driven");
    assert!(state.undriven_keyboard, "the keyboard was not noted");
    assert_eq!(state.keyboard_bits(), 0b10);
    assert!(!state.may_leave(), "the driver would leave with nobody told");
}

#[test]
fn a_driven_keyboard_is_told_as_driven_and_a_sensor_hub_as_nothing() {
    let (_r, state) = bound();
    assert_eq!(state.keyboard_bits(), 0b01);
    let hub = [0x06, 0x00, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x75, 0x08, 0x95, 0x02, 0x81, 0x02, 0xC0];
    let _r2 =
        rig_with(HidOverI2c::new(PAD, hub.to_vec(), 4, 0x04F3, 0x0003), Some((PAD, HID_DESC_REG)));
    let s = setup::run().expect("setup");
    assert_eq!(s.keyboard_bits(), 0, "a sensor hub was told as a keyboard");
    assert!(!s.undriven_keyboard);
}

fn lit_keyboard() -> (super::fixture::Rig, State) {
    choose_layout(None);
    let device = HidOverI2c::new(PAD, KEYBOARD_LEDS.to_vec(), 2 + 9, 0x04F3, 0x0004);
    let r = rig_with(device, Some((PAD, HID_DESC_REG)));
    let state = setup::run().expect("setup");
    take_events();
    let _ = r.pad.lock().take_commands();
    (r, state)
}

fn outputs(r: &super::fixture::Rig) -> Vec<Vec<u8>> {
    let cmds = r.pad.lock().take_commands();
    cmds.into_iter()
        .filter_map(|c| if let Command::OutputReport(d) = c { Some(d) } else { None })
        .collect()
}

#[test]
fn caps_lock_lights_the_i2c_keyboards_light_through_its_output_report() {
    let (r, mut state) = lit_keyboard();
    for report in [key(0x39), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    assert_eq!(outputs(&r), [vec![1, 0x02]], "Caps Lock under report id 1, bit 1");
    for report in [key(0x04), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    assert!(outputs(&r).is_empty(), "a key that changes no lock sent the light again");
    for report in [key(0x39), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    assert_eq!(outputs(&r), [vec![1, 0x00]], "the light went dark again");
}

#[test]
fn a_keyboard_without_a_light_or_an_output_register_is_sent_nothing() {
    let (r, mut state) = bound();
    for report in [key(0x39), UP] {
        r.pad.lock().push_input(&report);
        poll(&mut state);
    }
    assert!(outputs(&r).is_empty(), "a keyboard with no light was sent an output report");
    let (r, state) = lit_keyboard();
    let mut desc = state.descriptor;
    desc[12..14].fill(0);
    assert!(!crate::hid::write_output(state.i2c_port, state.addr, &desc, &[1, 2]));
    assert!(!crate::hid::write_output(state.i2c_port, state.addr, &state.descriptor, &[0; 9]));
    assert!(outputs(&r).is_empty(), "written with no output register or past the bound");
}

#[test]
fn a_keyboard_reset_with_caps_lock_on_has_its_light_sent_again() {
    choose_layout(None);
    let w = wired(HidOverI2c::new(PAD, KEYBOARD_LEDS.to_vec(), 2 + 9, 0x04F3, 0x0007));
    let mut state = setup::run().expect("setup");
    take_events();
    for (t, report) in [(1_000, key(0x39)), (1_010, UP)] {
        w.pad.lock().push_input(&report);
        pass(&mut state, t);
    }
    let lights = |w: &super::wired::Wired| -> Vec<Vec<u8>> {
        let cmds = w.pad.lock().take_commands();
        cmds.into_iter()
            .filter_map(|c| if let Command::OutputReport(d) = c { Some(d) } else { None })
            .collect()
    };
    assert_eq!(lights(&w), [vec![1, 0x02]], "Caps Lock did not light");
    // The line rings with nothing queued: the keyboard reset itself, its
    // light dark, and it is set up again.
    w.held.set(true);
    pass(&mut state, 1_100);
    w.held.set(false);
    assert_eq!(lights(&w), [vec![1, 0x02]], "the light stayed dark after the reset");
}
