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

//! The Terminal's scrollback on the whole Terminal as it ships. Shift with
//! Page Up reads back a page at a time and Page Down returns; typing comes
//! back to the end; and the history is bounded: once a program has written
//! more than it holds, the oldest lines are gone, whatever they were. That
//! it stays in the tab's memory is held in terminal_host_proofs
//! (scrollback_kept_host.rs).

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, KEY_BACKSPACE, KEY_ENTER, KEY_PAGE_DOWN, KEY_PAGE_UP, MOD_SHIFT,
};
use nonos_libc::show;

use super::frame::shoot;
use super::modes::DRIVERS;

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

/// Press a key and tick until a tick changes nothing more.
fn press(term: &mut Terminal, code: u32, flags: u16) {
    term.on_event(key(code, flags));
    for _ in 0..400 {
        if !term.on_tick() {
            break;
        }
    }
}

fn typed(term: &mut Terminal, text: &[u8]) {
    text.iter().for_each(|&c| press(term, u32::from(c), 0));
}

fn run(term: &mut Terminal, line: &[u8]) {
    typed(term, line);
    press(term, KEY_ENTER, 0);
}

/// A Terminal that ran `lines`, then `then`; the frame it paints.
fn session(lines: &[&[u8]], then: impl Fn(&mut Terminal)) -> Vec<u32> {
    framed(lines, then).0
}

/// What `session` paints, with the width of its frame.
fn framed(lines: &[&[u8]], then: impl Fn(&mut Terminal)) -> (Vec<u32>, usize) {
    let (w, h) = (1024, 768);
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    // A key typed in the street steps into the shell; the line is left empty.
    press(&mut term, u32::from(b'x'), 0);
    press(&mut term, KEY_BACKSPACE, 0);
    lines.iter().for_each(|l| run(&mut term, l));
    // Painted once, as a window is: the screen takes the window's size
    // before a key reads back through it.
    shoot(&mut term, w, h);
    then(&mut term);
    // The whole window, not the input row a key alone would repaint.
    term.paint_whole_next();
    let shot = shoot(&mut term, w, h);
    (shot.pixels, shot.at.width as usize)
}

fn back(n: usize) -> impl Fn(&mut Terminal) {
    move |t: &mut Terminal| (0..n).for_each(|_| press(t, KEY_PAGE_UP, MOD_SHIFT))
}

const SEQ: &[&[u8]] = &[b"seq 1 400"];

#[test]
fn shift_page_up_reads_back_and_page_down_returns() {
    let _alone = super::frame::alone();
    let live = session(SEQ, |_| {});
    let one = session(SEQ, back(1));
    assert!(one != live, "Shift+Page Up shows older lines");
    let two = session(SEQ, back(2));
    assert!(two != one, "and again, older still");
    let forward = session(SEQ, |t: &mut Terminal| {
        back(2)(t);
        press(t, KEY_PAGE_DOWN, MOD_SHIFT);
    });
    assert!(forward == one, "Shift+Page Down comes forward a page");
    let home = session(SEQ, |t: &mut Terminal| {
        back(2)(t);
        (0..2).for_each(|_| press(t, KEY_PAGE_DOWN, MOD_SHIFT));
    });
    assert!(home == live, "and back to the live screen");
    // Page Up alone does the same at the prompt.
    let plain = session(SEQ, |t: &mut Terminal| press(t, KEY_PAGE_UP, 0));
    assert!(plain == one);
}

#[test]
fn typing_comes_back_to_the_end() {
    let _alone = super::frame::alone();
    let typed_live = session(SEQ, |t: &mut Terminal| typed(t, b"ls"));
    let typed_back = session(SEQ, |t: &mut Terminal| {
        back(3)(t);
        typed(t, b"ls");
    });
    assert!(typed_back == typed_live, "a key typed while reading back shows the prompt");
}

#[test]
fn the_history_is_bounded_and_the_oldest_lines_go() {
    let _alone = super::frame::alone();
    // Far enough back to reach the top of whatever is kept.
    let top = back(400);
    // A short session keeps all of it: what ran before seq is still at the top.
    let short = session(&[b"seq 1 100"], &top);
    let short_more = session(&[b"echo first-4815", b"seq 1 100"], &top);
    assert!(short != short_more, "a short history keeps its first line");
    assert!(short == session(&[b"seq 1 100"], back(401)), "the top is a stop");
    // A long one keeps its last lines only: what ran first has gone, so
    // the two tops are the same lines of seq.
    let long = session(&[b"seq 1 4000"], &top);
    let long_more = session(&[b"echo first-4815", b"seq 1 4000"], &top);
    assert!(long == session(&[b"seq 1 4000"], back(401)), "the top of what is kept");
    assert!(long == long_more, "past the bound, the oldest lines are dropped");
    assert!(long != short, "and the top is further on than seq's first line");
}

/// The bar at the foot of a frame: its last forty rows.
fn foot((px, w): (Vec<u32>, usize), name: &str) -> Vec<u32> {
    super::png_file::save(&format!("terminal-scrollback-{name}"), &px, w as u32);
    px[px.len() - 40 * w..].to_vec()
}

#[test]
fn read_back_to_a_top_whose_older_lines_went_the_bar_says_so() {
    let _alone = super::frame::alone();
    let top = back(400);
    let live = foot(framed(&[b"seq 1 4000"], |_| {}), "live");
    let gone = foot(framed(&[b"seq 1 4000"], &top), "dropped");
    let kept = foot(framed(&[b"seq 1 100"], &top), "kept");
    let below = foot(framed(&[b"seq 1 4000"], back(3)), "below");
    assert!(gone != live, "at a top whose older lines went, the bar says so");
    assert!(kept == live, "a history that kept its start says nothing more");
    assert!(below == live, "nor does one read back short of its top");
}
