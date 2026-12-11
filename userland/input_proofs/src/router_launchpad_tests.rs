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
//! Super+Space, the chord of the Launchpad: Super alone of the modifiers with
//! Space, a press, reaches the shell over a focused window, as Super+L does;
//! the shell opens or puts away the Launchpad on it.

use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use crate::clients::world;
use crate::route::chord::is_launchpad_chord;
use crate::router_desk::*;

const A: u32 = 20;
const SPACE: u32 = 0x20;
const META: u16 = 1 << 3;
const SHIFT: u16 = 1;
const CTRL: u16 = 1 << 1;
const ALT: u16 = 1 << 2;

#[test]
fn super_space_alone_is_the_launchpad_chord() {
    assert!(is_launchpad_chord(INPUT_KIND_KEY_DOWN, SPACE, META));
    assert!(!is_launchpad_chord(INPUT_KIND_KEY_UP, SPACE, META));
    assert!(!is_launchpad_chord(INPUT_KIND_KEY_DOWN, SPACE, 0));
    for other in [SHIFT, CTRL, ALT] {
        assert!(!is_launchpad_chord(INPUT_KIND_KEY_DOWN, SPACE, META | other));
    }
    assert!(!is_launchpad_chord(INPUT_KIND_KEY_DOWN, b'l' as u32, META));
}

#[test]
fn super_space_reaches_the_shell_over_a_focused_window() {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 400, 400));
    world::set_focus(A);
    key_down(&mut ctx, SPACE, META);
    key_up(&mut ctx, SPACE, META);
    key_down(&mut ctx, SPACE, 0);
    let rx = sent();
    assert_eq!(of_kind(&rx, INPUT_KIND_KEY_DOWN), [(SHELL, SPACE), (A, SPACE)]);
    assert_eq!(of_kind(&rx, INPUT_KIND_KEY_UP), [(SHELL, SPACE)]);
}

#[test]
fn the_shell_opens_the_launchpad_on_it() {
    let chords = include_str!("../../capsule_desktop_shell/src/server/input/chords.rs");
    let at =
        chords.find("escape::is_launchpad_chord(kind, code, flags)").expect("the shell answers it");
    assert!(chords[at..].contains("crate::server::handlers::spotlight_toggle::toggle(ctx)"));
}
