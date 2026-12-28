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

//! A raise the shell grants the keyboard with moves the keys: the window
//! manager focuses and raises the top window of the process granted, in the
//! same step, as a press does (focus/granted.rs). The Terminal raised over a
//! full-screen City or an open Files takes the next key typed, whatever its
//! own focus ask comes to after.

use crate::focus::{granted_window, press_focus, FocusModel};
use crate::geometry::Rect;
use crate::window::{Kind, Visibility, Window, WindowTable};
use crate::z_order::ZStack;

const TERMINAL: (u32, u32) = (40, 0x5445_524D);
const CITY: (u32, u32) = (70, 0x4349_5459);

fn open(w: &mut WindowTable, z: &mut ZStack, who: (u32, u32), kind: Kind, shown: Visibility) {
    let window = Window {
        owner_pid: who.0,
        window_id: who.1,
        rect: Rect { x: 0, y: 30, width: 1920, height: 1050 },
        kind,
        visibility: shown,
        z: z.allocate(),
        in_use: true,
        full_screen: who == CITY,
        parent: 0,
        grab: false,
    };
    w.insert(window).expect("room in the table");
}

#[test]
fn a_granted_raise_gives_the_terminal_the_keys_over_a_full_screen_window() {
    let (mut w, mut z, mut focus) = (WindowTable::new(), ZStack::new(), FocusModel::new());
    open(&mut w, &mut z, TERMINAL, Kind::Normal, Visibility::Visible);
    open(&mut w, &mut z, CITY, Kind::Normal, Visibility::Visible);
    focus.set(CITY.0, CITY.1);
    let (pid, id) = granted_window(&w, |owner| owner == TERMINAL.0).expect("its window");
    assert_eq!((pid, id), TERMINAL);
    let p = press_focus(&mut w, &mut z, &mut focus, pid, id).expect("focused");
    assert!(p.focus_changed && p.raised);
    assert_eq!(focus.current().map(|f| (f.owner_pid, f.window_id)), Some(TERMINAL));
}

#[test]
fn the_top_shown_window_of_the_process_is_the_one_brought_forward() {
    let (mut w, mut z) = (WindowTable::new(), ZStack::new());
    let second = (TERMINAL.0, TERMINAL.1 + 1);
    open(&mut w, &mut z, TERMINAL, Kind::Normal, Visibility::Visible);
    open(&mut w, &mut z, second, Kind::Normal, Visibility::Visible);
    open(&mut w, &mut z, CITY, Kind::Normal, Visibility::Visible);
    assert_eq!(granted_window(&w, |o| o == TERMINAL.0), Some(second), "its newest on top");
    assert_eq!(granted_window(&w, |o| o == 99), None, "a process with no window");
}

#[test]
fn a_minimised_window_is_left_to_its_app_to_bring_back() {
    let (mut w, mut z) = (WindowTable::new(), ZStack::new());
    open(&mut w, &mut z, TERMINAL, Kind::Normal, Visibility::Minimized);
    assert_eq!(granted_window(&w, |o| o == TERMINAL.0), None);
}

#[test]
fn every_grant_to_a_running_process_brings_its_window_forward() {
    const HANDLER: &str = include_str!("../../capsule_wm/src/server/handlers/focus_grant.rs");
    assert_eq!(HANDLER.matches("bring_forward(ctx, target);").count(), 2, "a press and a pass");
    let passed =
        HANDLER.find("if ctx.grants.offer_passed(target, now, requester, holder) {").unwrap();
    let offer = HANDLER.find("ctx.grants.offer(target, now);").unwrap();
    let brings: Vec<usize> =
        HANDLER.match_indices("bring_forward(ctx, target);").map(|(i, _)| i).collect();
    assert!(passed < brings[0] && offer < brings[1], "each after its grant is held");
    assert!(HANDLER.contains("press_focus(&mut ctx.windows, &mut ctx.z, &mut ctx.focus, pid, id)"));
}
