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

//! A press asked about while the window manager raises another window, and
//! not answered in time, is never typed into the window that lost the
//! focus (router_focus_hold_tests.rs follows where it goes instead).

use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use crate::clients::world;
use crate::router_desk::*;

const A: u32 = 20;
const B: u32 = 21;

#[test]
fn an_unanswered_press_never_reaches_the_window_that_lost_the_focus() {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 300, 300));
    window(&mut ctx, B, (400, 0, 300, 300));
    world::set_focus(A);
    key_down(&mut ctx, b'k' as u32, 0);
    key_up(&mut ctx, b'k' as u32, 0);
    let _ = sent();
    world::with(|w| w.unanswered = 1);
    world::set_focus(B);
    key_down(&mut ctx, b'i' as u32, 0);
    key_up(&mut ctx, b'i' as u32, 0);
    let to_a = sent()
        .iter()
        .filter(|r| r.pid == A && (r.kind == INPUT_KIND_KEY_DOWN || r.kind == INPUT_KIND_KEY_UP))
        .count();
    assert_eq!(to_a, 0, "typed into the window the raise took the focus from");
}
