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

//! The tabs in the titlebar are the toolkit's `Tabs`: an inactive tab is
//! drawn flat, its label and close mark on the bar, and takes its shape when
//! the pointer is on it. Pointing at its close mark shows the tab round the
//! mark, so the mark is seen to close that tab and not to sit off its label
//! in space; the shape ends at the tab, the gap after it stays the bar.

use demo_screen_proofs::term::Terminal;
use demo_screen_proofs::terminal_switch_w;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer, MOD_CTRL, MOD_SHIFT};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::{SPACE, TABS_H};

fn event(kind: InputKind, flags: u16, code: u32, (x, y): (i32, i32)) -> InputEvent {
    InputEvent { kind, flags, code, x, y, delta_x: 0, delta_y: 0, timestamp_ns: 0 }
}

fn strip(t: &mut Terminal, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    t.paint_accessory(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    px
}

#[test]
fn pointing_at_an_inactive_tabs_close_mark_shows_the_tab_round_it() {
    let _alone = super::frame::alone();
    nonos_libc::show(1920, 1080, "driver.virtio_gpu0");
    let mut t = Terminal::new();
    crate::console::step_in(&mut t);
    let (w, h) = (1240u32, 700u32);
    let mut body = vec![0u32; (w * h) as usize];
    t.paint(&mut PaintBuffer { pixels: &mut body, stride_words: w, width: w, height: h });
    t.on_event(event(InputKind::KeyDown, MOD_CTRL | MOD_SHIFT, 0x54, (0, 0)));
    t.paint(&mut PaintBuffer { pixels: &mut body, stride_words: w, width: w, height: h });
    let (s, aw) = (scale(), t.titlebar_accessory_w());
    let (sh, md, gap) = (s.px(TABS_H), s.px(u32::from(SPACE.md)), s.px(u32::from(SPACE.xs)));
    let rest = strip(&mut t, aw, sh);
    let mid = (sh / 2) as i32;
    // The tabs start after the WORLD/CONSOLE switch.
    let sx = terminal_switch_w();
    t.on_accessory_event(event(InputKind::PointerAbs, 0, 0, ((sx + md + 2) as i32, mid)));
    let over = strip(&mut t, aw, sh);
    let cols: Vec<u32> =
        (0..rest.len()).filter(|&i| rest[i] != over[i]).map(|i| i as u32 % aw).collect();
    let (x0, x1) = (*cols.iter().min().expect("tab 0 lit"), cols.iter().max().unwrap() + 1);
    assert!(
        sx <= x0 && x0 <= sx + md + 2 && x1 + gap < aw,
        "tab 0, inactive, lights as a tab: {x0}..{x1}"
    );
    t.on_accessory_event(event(InputKind::PointerAbs, 0, 0, ((x1 - md / 2) as i32, mid)));
    let on_mark = strip(&mut t, aw, sh);
    let at = |px: &[u32], x: u32| px[(2 * aw + x) as usize];
    let (lane, after) = (x1 - md - 1, x1 + gap / 2);
    assert_ne!(at(&on_mark, lane), at(&rest, lane), "the tab shows round its close mark");
    assert_eq!(at(&on_mark, lane), at(&over, lane), "the same shape as the tab pointed at");
    assert_eq!(at(&on_mark, after), at(&rest, after), "the gap after the tab is the bar");
}
