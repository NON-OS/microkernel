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

//! `help` on the whole Terminal as it ships, at the largest text size
//! Settings offers with the Terminal zoomed all the way in: a 1024 by 768
//! screen holds the NARROW columns every row of bare `help` is held to
//! (terminal_line_proofs, help_narrow_tests.rs), and `help` and `help cd`
//! draw with no text of the window cut.

use demo_screen_proofs::term::dimensions::MAX_FONT_SCALE;
use demo_screen_proofs::term::Terminal;
use demo_screen_proofs::terminal_grid_size;
use nonos_app_skeleton::runner::chrome::quarters_for;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER, MOD_CTRL,
};
use nonos_libc::show;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::text::watch;
use nonos_toolkit::ttf::text_scale;

use super::frame::shoot;
use super::modes::DRIVERS;
use super::png_file::save;

/// The widest a row of bare `help` is: help_lines.rs NARROW.
const NARROW: usize = 42;
/// Ctrl and = makes the text one size larger.
const ZOOM_IN: u32 = 0x3D;
/// The largest Text size Settings offers.
const LARGEST: u8 = 7;

/// Puts the text size back however the test ends.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        text_scale::set_steps(1);
    }
}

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

/// The columns the Terminal's body holds on a `w` by `h` screen at zoom `zoom`.
fn columns(w: u32, h: u32, zoom: u32) -> usize {
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    let at = shoot(&mut term, w, h).at;
    let c = content_rect_at(at.width, at.height, false, quarters_for(w, h));
    let mut px = vec![0u32; (c.w * c.h) as usize];
    let fb = PaintBuffer { pixels: &mut px, stride_words: c.w, width: c.w, height: c.h };
    terminal_grid_size(&fb, zoom, false).0
}

#[test]
fn a_small_screen_at_the_largest_size_holds_every_row_of_help() {
    let _alone = super::frame::alone();
    let _restore = Restore;
    text_scale::set_steps(LARGEST);
    assert_eq!(columns(1024, 768, MAX_FONT_SCALE), NARROW, "NARROW is what the screen holds");
    // Larger screens hold more; the smallest zoom more again.
    for (w, h) in [(1280, 720), (1366, 768), (1920, 1080)] {
        assert!(columns(w, h, MAX_FONT_SCALE) >= NARROW, "{w}x{h}");
    }
    assert!(columns(1024, 768, 1) > NARROW);
}

#[test]
fn help_and_help_cd_draw_whole_at_the_largest_size() {
    let _alone = super::frame::alone();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    let _restore = Restore;
    text_scale::set_steps(LARGEST);
    let (w, h) = (1024, 768);
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    press(&mut term, u32::from(b'x'), 0);
    press(&mut term, KEY_BACKSPACE, 0);
    shoot(&mut term, w, h);
    (0..MAX_FONT_SCALE).for_each(|_| press(&mut term, ZOOM_IN, MOD_CTRL));
    let before = shoot(&mut term, w, h).pixels;
    for line in [&b"help"[..], b"help cd"] {
        line.iter().for_each(|&c| press(&mut term, u32::from(c), 0));
        press(&mut term, KEY_ENTER, 0);
        let _ = watch::take();
        term.paint_whole_next();
        let shot = shoot(&mut term, w, h);
        let name = String::from_utf8_lossy(line).replace(' ', "-");
        save(&format!("terminal-{name}-largest-{w}x{h}"), &shot.pixels, shot.at.width);
        let cut: Vec<String> =
            watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect();
        assert!(
            cut.is_empty(),
            "{}: {} runs cut:\n{}",
            String::from_utf8_lossy(line),
            cut.len(),
            cut.join("\n")
        );
        assert!(shot.pixels != before, "{} drew something", String::from_utf8_lossy(line));
    }
}
