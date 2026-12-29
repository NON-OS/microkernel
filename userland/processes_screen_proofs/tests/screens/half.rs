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
//! one. On each half no authority head and no legend entry is cut or meets
//! the next. Drawn from the one test that holds the scale.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for, work_area};
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::runner::snap_rule::{half, Side};
use nonos_app_skeleton::{App, PaintBuffer};
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::{line_height, MIN_UI_PX};
use nonos_toolkit::paint::measure_ttf;
use processes_screen_proofs::pm::ui::matrix_geom::{self as geom, entry_width, laid_in, MATRIX};
use processes_screen_proofs::pm::ui::pane_geom::pane_rect;
use processes_screen_proofs::pm::ui::screens::auth_cells::centres;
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
        nothing_cut(screen);
    }
}

/// On the right half of `dw` by `dh`, each authority head sets its code
/// whole inside its column, a hairline clear of the next, and its lines fit
/// the head's height; each legend entry fits its slot whole, inside the
/// pane, clear of the slot after it.
fn nothing_cut((dw, dh): (u32, u32)) {
    let (w, h) = half_content(dw, dh);
    let at = laid_in(pane_rect(w, h, false));
    line_up(w, h, &format!("{dw}x{dh} half"));
    let hair = scale().hair();
    assert_eq!(at.heads.len(), MATRIX.len(), "{dw}x{dh}: a head for each authority");
    for ((cell, set), (_, code)) in at.heads.iter().zip(MATRIX.iter()) {
        let joined: Vec<u8> = set.lines[..set.n].concat();
        assert_eq!(joined, code.to_vec(), "{dw}x{dh}: the head is its code, never cut");
        for line in &set.lines[..set.n] {
            let lw = measure_ttf(core::str::from_utf8(line).unwrap(), set.px).max(0) as u32;
            assert!(lw + 2 * hair <= cell.w, "{dw}x{dh}: {line:?} is wider than its column");
        }
        if set.n == 2 {
            let small = scale().font(MIN_UI_PX);
            let whole = measure_ttf(core::str::from_utf8(code).unwrap(), small).max(0) as u32;
            assert!(whole + 2 * hair > cell.w, "{dw}x{dh}: {code:?} split though it fits whole");
        }
        let tall = line_height(set.px).max(1) as u32 * set.n as u32;
        assert!(tall <= cell.h, "{dw}x{dh}: {code:?} is taller than its head");
    }
    for (i, slot) in at.slots.iter().enumerate() {
        assert!(entry_width(i, at.legend_px) <= slot.w, "{dw}x{dh}: legend entry {i} is cut");
        assert!(slot.x + slot.w <= at.pane.x + at.pane.w, "{dw}x{dh}: entry {i} leaves the pane");
        assert!(slot.y + slot.h <= at.pane.y + at.pane.h, "{dw}x{dh}: entry {i} leaves the pane");
        if let Some(next) = at.slots.get(i + 1).filter(|n| n.y == slot.y) {
            assert!(slot.x + slot.w < next.x, "{dw}x{dh}: entry {i} meets the next");
        }
    }
}

/// In a window `w` by `h`, every authority head is set at one size, and
/// each column's marks stand under the middle of its head's words, as the
/// head draws them centred across the column.
pub fn line_up(w: u32, h: u32, at: &str) {
    use nonos_toolkit::widgets::{Rect, Table};
    let pane = pane_rect(w, h, false);
    let laid = laid_in(pane);
    let px = laid.heads[0].1.px;
    assert!(laid.heads.iter().all(|(_, s)| s.px == px), "{at}: heads at more than one size");
    let grid = Rect { h: geom::grid_h(pane.w, pane.h), ..pane };
    let marks = centres(&Table::new(&geom::cols()), grid);
    assert_eq!(marks.len(), MATRIX.len(), "{at}: a column of marks for each authority");
    for ((cell, set), mark) in laid.heads.iter().zip(marks) {
        let line = core::str::from_utf8(set.lines[0]).unwrap();
        let lw = measure_ttf(line, set.px).max(0) as u32;
        let words = cell.x + cell.w.saturating_sub(lw) / 2 + lw / 2;
        assert!(words.abs_diff(mark) <= 1, "{at}: {line:?} at {words}, its marks at {mark}");
    }
}
