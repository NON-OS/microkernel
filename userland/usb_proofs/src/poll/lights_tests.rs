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

//! A keyboard's Caps Lock light follows its lock: a press of Caps Lock
//! sends SET_REPORT(Output) to the keyboard's own interface with the output
//! report in the data stage, once per change: a boot keyboard's one byte,
//! or the report a report keyboard's descriptor lays out, under its report
//! ID. A keyboard that refuses is asked again only when the lock changes;
//! other interfaces are sent nothing.

use super::feeding::feed;
use crate::descriptors::HidKind;
use crate::endpoints::ep;
use crate::state::State;
use crate::xhci::{refuse_out, sent_out, Setup};
use nonos_libc::reset;

const CAPS: [u8; 8] = [0, 0, 0x39, 0, 0, 0, 0, 0];
const UP: [u8; 8] = [0; 8];
const A: [u8; 8] = [0, 0, 0x04, 0, 0, 0, 0, 0];

fn set_report(iface: u16) -> Setup {
    Setup::new(0x21, 0x09, 0x0200, iface, 1)
}

fn fresh() -> State {
    reset();
    refuse_out(0);
    let _ = sent_out();
    State::new()
}

#[test]
fn caps_lock_lights_and_darkens_the_keyboards_own_light() {
    let mut state = fresh();
    let mut k = ep(1, 4, 3, HidKind::Keyboard);
    k.iface = 2;
    feed(&mut state, &mut k, &CAPS);
    assert_eq!(sent_out(), vec![(4, set_report(2), vec![0x02])], "lit on the press");
    feed(&mut state, &mut k, &UP);
    feed(&mut state, &mut k, &A);
    feed(&mut state, &mut k, &UP);
    assert_eq!(sent_out(), vec![], "nothing while the lock stays");
    feed(&mut state, &mut k, &CAPS);
    assert_eq!(sent_out(), vec![(4, set_report(2), vec![0x00])], "dark on the next press");
}

#[test]
fn a_keyboard_that_refuses_is_asked_again_only_on_the_next_change() {
    let mut state = fresh();
    let mut k = ep(1, 4, 3, HidKind::Keyboard);
    refuse_out(-32);
    feed(&mut state, &mut k, &CAPS);
    feed(&mut state, &mut k, &UP);
    feed(&mut state, &mut k, &A);
    assert_eq!(sent_out().len(), 1, "once for the change");
    feed(&mut state, &mut k, &CAPS);
    assert_eq!(sent_out().len(), 1, "once for the next");
    refuse_out(0);
}

#[test]
fn a_keyboard_typing_without_caps_lock_is_sent_nothing() {
    let mut state = fresh();
    let mut k = ep(1, 4, 3, HidKind::Keyboard);
    for r in [A, UP, A, UP] {
        feed(&mut state, &mut k, &r);
    }
    assert_eq!(sent_out(), vec![]);
}

#[test]
fn a_mouse_or_a_tablet_is_sent_no_light() {
    let mut state = fresh();
    let (mut m, mut t) = (ep(1, 4, 3, HidKind::Mouse), ep(2, 5, 3, HidKind::Report));
    feed(&mut state, &mut m, &[1, 0, 0, 0]);
    feed(&mut state, &mut t, &[1, 0, 0, 0, 0, 0]);
    assert_eq!(sent_out(), vec![]);
}

#[test]
fn each_keyboard_keeps_its_own_light() {
    let mut state = fresh();
    let (mut a, mut b) = (ep(1, 4, 3, HidKind::Keyboard), ep(2, 5, 3, HidKind::Keyboard));
    feed(&mut state, &mut a, &CAPS);
    feed(&mut state, &mut b, &A);
    assert_eq!(sent_out(), vec![(4, set_report(0), vec![0x02])], "b's lock is its own, still off");
}

#[test]
fn a_report_keyboard_is_lit_through_the_output_report_its_descriptor_lays_out() {
    use crate::descriptors::report::parse;
    use crate::hid::{Device, ReportDevice};
    use crate::report::vectors::KEYBOARD_LISTED_LEDS;
    let mut state = fresh();
    let mut k = ep(1, 4, 3, HidKind::Report);
    k.dev = Device::Report(Box::new(ReportDevice::new(parse(KEYBOARD_LISTED_LEDS).unwrap())));
    k.iface = 1;
    feed(&mut state, &mut k, &[1, 0, 0x39, 0, 0, 0, 0, 0]);
    let lit = Setup::new(0x21, 0x09, 0x0201, 1, 2);
    assert_eq!(sent_out(), vec![(4, lit, vec![1, 0x02])], "lit under report ID 1");
    feed(&mut state, &mut k, &[1, 0, 0, 0, 0, 0, 0, 0]);
    feed(&mut state, &mut k, &[1, 0, 0x39, 0, 0, 0, 0, 0]);
    assert_eq!(sent_out(), vec![(4, lit, vec![1, 0x00])], "dark on the next press");
}

#[test]
fn a_report_keyboard_without_a_light_is_sent_nothing() {
    use crate::descriptors::report::parse;
    use crate::hid::{Device, ReportDevice};
    use crate::report::vectors::KEYBOARD;
    let mut state = fresh();
    let mut k = ep(1, 4, 3, HidKind::Report);
    let mut desc = KEYBOARD.to_vec();
    // Its LED page made a vendor one: the outputs light nothing known.
    let at = desc.windows(2).position(|w| w == [0x05, 0x08]).expect("the LED page");
    desc[at + 1] = 0x09;
    k.dev = Device::Report(Box::new(ReportDevice::new(parse(&desc).unwrap())));
    feed(&mut state, &mut k, &[0, 0, 0x39, 0, 0, 0, 0, 0]);
    assert_eq!(sent_out(), vec![]);
}
