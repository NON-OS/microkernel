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

//! Each screen of the process manager, reached with its number key as a user
//! reaches it, and the key help, drawn into the content area the runner gives
//! the window on a 1080p, 1440p and 2160p canvas.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer};
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use processes_screen_proofs::pm::ProcessManager;

use crate::golden::check;
use crate::shot::Shot;

/// Each canvas and the scale, in quarters, the runner is held to pick for it.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

/// Each frame and the key pressed to reach it from the window as it opens.
const STATES: [(&str, u8); 7] = [
    ("processes_01_overview", b'1'),
    ("processes_02_table", b'2'),
    ("processes_03_cpu", b'3'),
    ("processes_04_memory", b'4'),
    ("processes_05_authority", b'5'),
    ("processes_06_security", b'6'),
    ("processes_07_keys", b'?'),
];

pub fn key(code: u8) -> InputEvent {
    let (flags, x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0, 0);
    let (kind, code) = (InputKind::KeyDown, u32::from(code));
    InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns }
}

/// The window sized as fit_display sizes it, with no dock band: the logical
/// manifest scaled, then fitted to the canvas.
fn shot((dw, dh, quarters): (u32, u32, u32), press: u8) -> Shot {
    assert_eq!(quarters_for(dw, dh), quarters, "the scale the runner picks for {dw}x{dh}");
    learn_display(dw, dh);
    let mut pm = ProcessManager::new();
    let mut m = pm.manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters);
    let (w, h) = (c.w, c.h);
    pm.on_tick();
    pm.on_event(key(press));
    let mut px = vec![0u32; (w * h) as usize];
    pm.paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_process_manager_matches_its_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, press) in STATES {
            let drawn = shot(canvas, press);
            if press == b'5' {
                crate::half::line_up(drawn.w, drawn.h, &format!("{name} {}x{}", drawn.w, drawn.h));
            }
            check(name, &drawn);
        }
    }
    crate::half::check_halves();
}
