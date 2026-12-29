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

//! Super and an arrow, a press, reaches the shell over a focused window, as
//! Super+Space does, and its release follows it there; with another modifier
//! held, or no Super, the arrow is the window's own. The shell passes the
//! side on to the window that has focus.

use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use crate::clients::world;
use crate::route::chord::snap_side;
use crate::router_desk::*;

const A: u32 = 20;
const UP: u32 = 0x1201;
const DOWN: u32 = 0x1202;
const LEFT: u32 = 0x1203;
const RIGHT: u32 = 0x1204;
const META: u16 = 1 << 3;
const SHIFT: u16 = 1;
const CTRL: u16 = 1 << 1;
const ALT: u16 = 1 << 2;

#[test]
fn super_and_an_arrow_alone_name_a_side() {
    let sides = [(LEFT, 1), (RIGHT, 2), (UP, 3), (DOWN, 4)];
    for (arrow, side) in sides {
        assert_eq!(snap_side(INPUT_KIND_KEY_DOWN, arrow, META), Some(side));
        assert_eq!(snap_side(INPUT_KIND_KEY_UP, arrow, META), None);
        assert_eq!(snap_side(INPUT_KIND_KEY_DOWN, arrow, 0), None);
        for other in [SHIFT, CTRL, ALT] {
            assert_eq!(snap_side(INPUT_KIND_KEY_DOWN, arrow, META | other), None);
        }
    }
    assert_eq!(snap_side(INPUT_KIND_KEY_DOWN, 0x1205, META), None, "Home is no arrow");
    assert_eq!(snap_side(INPUT_KIND_KEY_DOWN, b'l' as u32, META), None);
}

#[test]
fn super_and_an_arrow_reach_the_shell_over_a_focused_window() {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 400, 400));
    world::set_focus(A);
    key_down(&mut ctx, LEFT, META);
    key_up(&mut ctx, LEFT, META);
    key_down(&mut ctx, LEFT, 0);
    key_down(&mut ctx, RIGHT, META | SHIFT);
    let rx = sent();
    assert_eq!(of_kind(&rx, INPUT_KIND_KEY_DOWN), [(SHELL, LEFT), (A, LEFT), (A, RIGHT)]);
    assert_eq!(of_kind(&rx, INPUT_KIND_KEY_UP), [(SHELL, LEFT)]);
}

#[test]
fn the_shell_passes_the_side_on_to_the_focused_window() {
    let chords = include_str!("../../capsule_desktop_shell/src/server/input/chords.rs");
    let at = chords.find("escape::snap_side(kind, code, flags)").expect("the shell answers it");
    assert!(chords[at..].contains("crate::server::handlers::snap_key::snap(ctx, side)"));
    let snap = include_str!("../../capsule_desktop_shell/src/server/handlers/snap_key.rs");
    assert!(snap.contains("ctx.switch.focus()"), "to the window that has focus");
    assert!(snap.contains("ipc_send_to_pid(pid, &snap_frame(side))"));
}
