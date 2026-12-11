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

//! The quiet boot: the emblem, lit, and one bar of the steps done, with
//! nothing else in view. An installed machine boots this way unless a key
//! asks for the menu; every check runs and is logged as in the full
//! splash, and a refusal still takes the whole screen.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::display::fx::clear_region;
use crate::display::gop::{get_dimensions, is_initialized};
use crate::display::ink::palette::{BAD, BORDER, CYAN, TEXT_3};
use crate::display::ink::{
    draw_captions, draw_emblem, label_centered, metrics, round_rect, scene, Scene, Style,
};
use crate::display::version::version_label;

static QUIET: AtomicBool = AtomicBool::new(false);

/// Draw the boot quietly from now on, or in full.
pub fn set_quiet(on: bool) {
    QUIET.store(on, Ordering::Relaxed);
}

pub fn is_quiet() -> bool {
    QUIET.load(Ordering::Relaxed)
}

/// The quiet screen: the brand frame centred a little above the middle,
/// its captions, and the bar under them.
#[derive(Clone, Copy)]
pub struct Quiet {
    pub s: Scene,
    pub bar: (u32, u32, u32),
    pub hint_y: u32,
}

pub fn quiet() -> Quiet {
    let mut s = scene(0);
    let (w, h) = get_dimensions();
    let mono = metrics(Style::Mono);
    let (_, _, fw, fh) = s.frame;
    let below = mono.line * 4 + s.u + 8 * s.u;
    let y = h.saturating_sub(fh + below) * 9 / 20;
    s.frame = (w.saturating_sub(fw) / 2, y, fw, fh);
    let bar_w = fw * 3 / 2;
    let bar_y = y + fh + mono.line * 4 + s.u + 6 * s.u;
    Quiet { s, bar: (w.saturating_sub(bar_w) / 2, bar_y, bar_w), hint_y: s.footer_y + mono.line }
}

/// The whole quiet screen, the bar at `done` of `total` steps, the hint
/// saying whether a key has asked for the boot options.
pub fn draw_quiet(done: u32, total: u32, failed: bool, asked: bool) {
    if !is_initialized() {
        return;
    }
    crate::display::fx::fill_atmosphere();
    let q = quiet();
    draw_emblem(&q.s, 1000, CYAN, true);
    draw_captions(&q.s, b"VERIFIED BOOT", TEXT_3, version_label().as_bytes(), TEXT_3);
    draw_quiet_bar(done, total, failed);
    draw_quiet_hint(asked);
}

/// The bar alone, redrawn as a step ends.
pub fn draw_quiet_bar(done: u32, total: u32, failed: bool) {
    if !is_initialized() {
        return;
    }
    let (x, y, w) = quiet().bar;
    round_rect(x, y, w, 2, 1, BORDER);
    let fill = (w * done.min(total) / total.max(1)).max(2);
    round_rect(x, y, fill, 2, 1, if failed { BAD } else { CYAN });
}

/// The line at the foot of the quiet screen: that a key opens the boot
/// options, or, once one has, that they open when the checks are done.
pub fn draw_quiet_hint(asked: bool) {
    if !is_initialized() {
        return;
    }
    let q = quiet();
    let (w, _) = get_dimensions();
    let mono = metrics(Style::Mono);
    clear_region(0, q.hint_y, w, mono.line);
    let (text, color): (&[u8], u32) = if asked {
        (b"BOOT OPTIONS OPEN WHEN THE CHECKS ARE DONE", CYAN)
    } else {
        (b"ANY KEY FOR BOOT OPTIONS", TEXT_3)
    };
    label_centered(0, w, q.hint_y, text, color);
}

/// Whether the step list, the log line and the footer stay off the screen:
/// a quiet boot, or the ledger drawing the boot.
pub fn panels_off() -> bool {
    is_quiet() || super::ledger::live::on()
}
