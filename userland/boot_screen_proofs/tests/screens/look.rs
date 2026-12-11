// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The looks a person can choose at the menu: large text draws the ledger
//! and the menu larger and still inside the screen, high contrast lifts the
//! ledger text to the high contrast set, and every look keeps its golden.

use boot_screen_proofs::bootmenu::{default_entry, paint};
use boot_screen_proofs::display::boot::ledger::{
    self as boot_ledger, draw_ledger, live, Outcome, Status, IMAGE, MEASURE, PROOF, ROLLBACK,
    SIGNATURE,
};
use boot_screen_proofs::display::boot::stage::StageStatus;
use boot_screen_proofs::display::look::{set_look, CONTRAST, LARGE, STILL};
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::{shoot, Shot};

use crate::golden::check;
use crate::ink::{ground, inked};
use crate::ledger::ledger;
use crate::menu_frame::machine;
use crate::modes::PAD;
use crate::png::save;

/// The screen `draw` paints with look `v`, the look cleared after.
fn with(v: u8, w: u32, h: u32, pad: u32, draw: impl FnOnce()) -> Shot {
    shoot(w, h, pad, || {
        set_look(v);
        draw();
        set_look(0);
    })
}

/// The rows a shot holds ink on, first to last.
fn rows(s: &Shot) -> (u32, u32) {
    let inked =
        |y: u32| s.px[(y * s.w) as usize..((y + 1) * s.w) as usize].iter().any(|&p| p & 0xFF > 200);
    let first = (0..s.h).find(|&y| inked(y)).unwrap_or(0);
    (first, (0..s.h).rev().find(|&y| inked(y)).unwrap_or(0))
}

#[test]
fn large_text_draws_the_ledger_larger_inside_the_screen() {
    for (w, h) in [(1024, 768), (1920, 1080)] {
        let l = ledger(3, w, h);
        let plain = with(0, w, h, 0, || draw_ledger(&l));
        let large = with(LARGE, w, h, 0, || draw_ledger(&l));
        let (a, b) = (rows(&plain), rows(&large));
        assert!(b.1 - b.0 > a.1 - a.0, "large text spans more rows at {w}x{h}");
        assert!(inked(&large, &ground(w, h)).is_some(), "drawn at {w}x{h}");
        save("look_ledger_large", &large);
    }
}

#[test]
fn high_contrast_lifts_the_ledger_text() {
    let (w, h) = (1920, 1080);
    let mut l = ledger(2, w, h);
    l.lines[2].status = Status::Refused;
    l.outcome = Outcome::Refused(2);
    let plain = with(0, w, h, 0, || draw_ledger(&l));
    let hc = with(CONTRAST, w, h, 0, || draw_ledger(&l));
    /* The brightest grey on the labels of the two passed lines, left of
    the mark: 55% white, then white. */
    let peak = |s: &Shot| {
        (540..610)
            .flat_map(|y| (640..760).map(move |x| (x, y)))
            .map(|(x, y)| s.px[(y * s.w + x) as usize] & 0xFF)
            .max()
            .unwrap_or(0)
    };
    assert!(peak(&plain) < 160 && peak(&hc) > 240, "labels {} then {}", peak(&plain), peak(&hc));
    check("look_ledger_contrast", &hc);
    let (w, h) = (3840, 2160);
    let mut l = ledger(2, w, h);
    l.lines[2].status = Status::Refused;
    l.outcome = Outcome::Refused(2);
    let hc = with(CONTRAST, w, h, 0, || draw_ledger(&l));
    check("look_ledger_contrast", &hc);
}

#[test]
fn large_text_raises_the_menu_and_keeps_its_golden() {
    let sec = machine();
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        let shot = with(LARGE, w, h, PAD, || {
            paint(default_entry(), 10, 10, &sec, BootDevice::UsbStick);
        });
        check("look_menu_large", &shot);
    }
}

#[test]
fn still_motion_skips_the_completion_delay() {
    with(STILL, 1920, 1080, 0, || {
        live::start();
        for line in [MEASURE, SIGNATURE, ROLLBACK, PROOF, IMAGE] {
            live::event(line, StageStatus::Running);
            live::event(line, StageStatus::Success);
        }
        let stalls = std::cell::Cell::new(0);
        assert!(boot_ledger::verified(|_| stalls.set(stalls.get() + 1)));
        assert_eq!(stalls.get(), 0);
    });
}
