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

//! `ps` in the Terminal at its largest text size (Ctrl and + to the end),
//! held to the pictures in tests/goldens: on the widest screen the table of
//! each process's name, what it is doing and its memory in MB; on the
//! smallest, where the table does not fit, each process on two lines.

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, KEY_BACKSPACE, KEY_ENTER, MOD_CTRL};
use nonos_libc::show;

use super::frame::shoot;
use super::golden::check;
use super::modes::DRIVERS;
use super::png_file::save;
use super::shot::Shot;

/// Ctrl and = makes the text one size larger; the Terminal has six.
const ZOOM_IN: u32 = 0x3D;
const SIZES: usize = 6;

fn key(code: u32, flags: u16) -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

fn press(term: &mut Terminal, code: u32, flags: u16) {
    term.on_event(key(code, flags));
    (0..4).for_each(|_| _ = term.on_tick());
}

/// The Terminal at `w` x `h`, its text made larger `larger` times, after
/// `ps`.
fn drawn(w: u32, h: u32, larger: usize) -> Shot {
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    // A key typed in the street steps into the shell; the line is left empty.
    press(&mut term, u32::from(b'x'), 0);
    press(&mut term, KEY_BACKSPACE, 0);
    (0..larger).for_each(|_| press(&mut term, ZOOM_IN, MOD_CTRL));
    b"ps".iter().for_each(|&c| press(&mut term, u32::from(c), 0));
    press(&mut term, KEY_ENTER, 0);
    let shot = shoot(&mut term, w, h);
    save(&format!("terminal-ps-{larger}-{w}x{h}"), &shot.pixels, shot.at.width);
    Shot { w: shot.at.width, h: shot.at.height, px: shot.pixels }
}

/// Columns `x` and rows `y` of `shot`: the command, the head of the table
/// and its first rows, left of the empty body; the title, header and hint
/// bar are held by other goldens, and every row by the host tests.
fn crop(shot: &Shot, x: (u32, u32), y: (u32, u32)) -> Shot {
    let mut px = Vec::with_capacity(((x.1 - x.0) * (y.1 - y.0)) as usize);
    for row in y.0..y.1 {
        let at = (shot.w * row) as usize;
        px.extend_from_slice(&shot.px[at + x.0 as usize..at + x.1 as usize]);
    }
    Shot { w: x.1 - x.0, h: y.1 - y.0, px }
}

#[test]
fn ps_reads_whole_at_the_largest_text_size() {
    let _alone = super::frame::alone();
    for (w, h, x, y, name) in [
        (1920, 1080, (0, 600), (96, 312), "terminal_ps_largest_1920x1080"),
        (1024, 768, (0, 460), (76, 246), "terminal_ps_largest_1024x768"),
    ] {
        let largest = drawn(w, h, SIZES - 1);
        assert!(largest.px == drawn(w, h, SIZES).px, "{w}x{h}: a size larger than the largest");
        assert!(largest.px != drawn(w, h, 0).px, "{w}x{h}: the text did not grow");
        check(name, &crop(&largest, x, y));
    }
}
