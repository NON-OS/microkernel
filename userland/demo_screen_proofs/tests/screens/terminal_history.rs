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

//! The Terminal's command history on Up and Down, on the whole Terminal as
//! it ships. Up brings back the commands run, newest first, and a line
//! recalled paints as the same line typed would; Down walks back and, past
//! the newest, gives back what was typed before Up; a line begun before Up
//! recalls only the commands that start with it. That the history stays in
//! the tab's memory is held in terminal_host_proofs (history_kept_host.rs).

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, KEY_BACKSPACE, KEY_DOWN, KEY_ENTER, KEY_UP};
use nonos_libc::show;

use super::frame::shoot;
use super::modes::DRIVERS;

const KIWI: &[u8] = b"echo kiwi-4815";
const PLUM: &[u8] = b"echo plum-1623";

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

fn typed(term: &mut Terminal, text: &[u8]) {
    text.iter().for_each(|&c| press(term, u32::from(c), 0));
}

/// A Terminal that ran KIWI and then PLUM, then `then`; the frame it paints.
fn session(then: impl Fn(&mut Terminal)) -> Vec<u32> {
    let (w, h) = (1024, 768);
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    // A key typed in the street steps into the shell; the line is left empty.
    press(&mut term, u32::from(b'x'), 0);
    press(&mut term, KEY_BACKSPACE, 0);
    for line in [KIWI, PLUM] {
        typed(&mut term, line);
        press(&mut term, KEY_ENTER, 0);
    }
    then(&mut term);
    shoot(&mut term, w, h).pixels
}

#[test]
fn up_and_down_walk_the_commands_run() {
    let _alone = super::frame::alone();
    let up = |n: usize| move |t: &mut Terminal| (0..n).for_each(|_| press(t, KEY_UP, 0));
    let typing = |line: &'static [u8]| move |t: &mut Terminal| typed(t, line);
    let newest = session(up(1));
    assert!(newest == session(typing(PLUM)), "Up recalls the newest command as typed");
    let older = session(up(2));
    assert!(older == session(typing(KIWI)), "Up again recalls the one before it");
    assert!(older == session(up(3)), "past the oldest, Up stays on it");
    let down = session(|t: &mut Terminal| {
        (0..2).for_each(|_| press(t, KEY_UP, 0));
        press(t, KEY_DOWN, 0);
    });
    assert!(down == newest, "Down walks back to the newer command");
    let begun = session(|t: &mut Terminal| {
        typed(t, b"echo k");
        press(t, KEY_UP, 0);
    });
    assert!(begun == older, "a line begun recalls only what starts with it");
    let back = session(|t: &mut Terminal| {
        typed(t, b"ec");
        press(t, KEY_UP, 0);
        press(t, KEY_DOWN, 0);
    });
    assert!(back == session(typing(b"ec")), "Down past the newest gives back what was typed");
}
