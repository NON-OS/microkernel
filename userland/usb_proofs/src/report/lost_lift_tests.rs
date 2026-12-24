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

//! A touchscreen or pen whose lift report is lost lets its contact up once
//! it has gone unheard for SILENT_MS, and not a tick sooner; one still
//! touching keeps it down, and QEMU's tablet, which reports only on change,
//! never times out.

use super::layout;
use super::vectors::QEMU_TABLET;
use super::vectors_more::{PEN, TOUCHSCREEN};
use crate::hid::tablet::SILENT_MS;
use crate::hid::{Device, ReportDevice};
use nonos_libc::{reset, take_posted, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP};

const TOUCH: [u8; 6] = [1, 0x03, 0x00, 0x08, 0x00, 0x08];
const LIFT: [u8; 6] = [1, 0x00, 0x00, 0x08, 0x00, 0x08];
const PEN_DOWN: [u8; 5] = [0x05, 0x00, 0x40, 0x00, 0x40];
const PEN_HOVER: [u8; 5] = [0x04, 0x00, 0x40, 0x00, 0x40];

fn device(desc: &[u8]) -> Device {
    Device::Report(Box::new(ReportDevice::new(layout(desc))))
}

/// The button downs and ups posted since the last look.
fn buttons() -> (usize, usize) {
    let all = take_posted();
    let n = |kind| all.iter().filter(|e| e.kind == kind).count();
    (n(INPUT_KIND_BUTTON_DOWN), n(INPUT_KIND_BUTTON_UP))
}

#[test]
fn a_touch_whose_lift_is_lost_is_let_up_at_the_silence_and_not_before() {
    reset();
    let mut dev = device(TOUCHSCREEN);
    dev.feed(&TOUCH);
    dev.tick(1000);
    assert_eq!(buttons(), (1, 0));
    for now in (1001..1000 + SILENT_MS).step_by(16) {
        dev.tick(now);
    }
    dev.tick(1000 + SILENT_MS - 1);
    assert_eq!(buttons(), (0, 0), "let up before the silence");
    dev.tick(1000 + SILENT_MS);
    assert_eq!(buttons(), (0, 1));
    dev.tick(1000 + 10 * SILENT_MS);
    assert_eq!(buttons(), (0, 0), "let up twice");
}

#[test]
fn a_finger_still_reporting_stays_down_and_its_lift_lets_it_up_once() {
    reset();
    let mut dev = device(TOUCHSCREEN);
    for now in (0..5000).step_by(10) {
        dev.feed(&TOUCH);
        dev.tick(now);
    }
    assert_eq!(buttons(), (1, 0));
    dev.feed(&LIFT);
    dev.tick(5000);
    dev.tick(5000 + 2 * SILENT_MS);
    assert_eq!(buttons(), (0, 1));
}

#[test]
fn a_lift_that_comes_late_posts_no_second_up_and_a_new_touch_goes_down() {
    reset();
    let mut dev = device(TOUCHSCREEN);
    dev.feed(&TOUCH);
    dev.tick(0);
    dev.tick(SILENT_MS);
    assert_eq!(buttons(), (1, 1));
    dev.feed(&LIFT);
    dev.tick(SILENT_MS + 1);
    assert_eq!(buttons(), (0, 0));
    dev.feed(&TOUCH);
    dev.tick(SILENT_MS + 2);
    assert_eq!(buttons(), (1, 0));
}

#[test]
fn a_pen_on_the_glass_is_let_up_and_one_hovering_posts_nothing() {
    reset();
    let mut dev = device(PEN);
    dev.feed(&PEN_DOWN);
    dev.tick(0);
    dev.tick(SILENT_MS);
    assert_eq!(buttons(), (1, 1));
    dev.feed(&PEN_HOVER);
    for now in (SILENT_MS..20 * SILENT_MS).step_by(16) {
        dev.tick(now);
    }
    assert_eq!(buttons(), (0, 0));
}

#[test]
fn qemus_tablet_holds_its_button_through_any_silence() {
    reset();
    let mut dev = device(QEMU_TABLET);
    dev.feed(&[0x01, 0x00, 0x40, 0x00, 0x40, 0x00]);
    for now in (0..100 * SILENT_MS).step_by(16) {
        dev.tick(now);
    }
    assert_eq!(buttons(), (1, 0));
    dev.release_all();
    assert_eq!(buttons(), (0, 1));
}
