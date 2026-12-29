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

//! The process manager on the right half of the screen, as it opens beside
//! the Terminal: the content area a half gives the window on a 1366x768, a
//! 1080p and a 2160p screen, with no dock band, at its overview, its table
//! and its authority screen. Its least size fits each half, so it asks for
//! one. Drawn from the one test that holds the scale.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for, work_area};
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::runner::snap_rule::{half, Side};
use nonos_app_skeleton::{App, PaintBuffer};
use nonos_toolkit::decorations::content_rect_at;
use processes_screen_proofs::pm::ProcessManager;

use crate::golden::check;
use crate::shot::Shot;
use crate::window::key;

/// The screens a half is drawn on.
const SCREENS: [(u32, u32); 3] = [(1366, 768), (1920, 1080), (3840, 2160)];

/// Each frame and the key pressed to reach it.
const STATES: [(&str, u8); 3] = [
    ("processes_half_01_overview", b'1'),
    ("processes_half_02_table", b'2'),
    ("processes_half_05_authority", b'5'),
];

/// The content area of a window on the right half of a `dw` by `dh` screen.
pub fn half_content(dw: u32, dh: u32) -> (u32, u32) {
    learn_display(dw, dh);
    let q = quarters_for(dw, dh);
    let (_, _, w, h) = half(Side::Right, work_area(dw, dh, 0), q);
    let c = content_rect_at(w, h, false, q);
    (c.w, c.h)
}

fn shot((dw, dh): (u32, u32), press: u8) -> Shot {
    let (w, h) = half_content(dw, dh);
    let mut pm = ProcessManager::new();
    pm.on_tick();
    pm.on_event(key(press));
    let mut px = vec![0u32; (w * h) as usize];
    pm.paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

pub fn check_halves() {
    let named = ProcessManager::new().min_size().expect("Processes names its least size");
    for screen in SCREENS {
        let (dw, dh) = screen;
        half_content(dw, dh);
        assert!(takes_half(named_least(named, dw, dh), dw, dh, 0), "{dw}x{dh}: no half");
        for (name, press) in STATES {
            check(name, &shot(screen, press));
        }
    }
}
