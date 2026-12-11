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
//! A Bluetooth device paired by Just Works while the session is locked and
//! no trusted-band hold is live, as at the start of every lock or with the
//! compositor stalled (NKA-2026-115): its keys go nowhere and the shell is
//! told once; an authenticated keyboard still types at the lock screen;
//! and once unlocked, the Just Works keyboard reaches its window again.

use crate::clients::world;
use crate::router_tests::router_bond_kit::*;
use crate::router_desk::*;

const A: u32 = 20;
const KEY_X: u32 = b'x' as u32;

fn locked_without_a_hold() -> crate::state::Context {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 400, 400));
    world::set_focus(A);
    ctx.session_locked = true;
    ctx.trusted = None;
    ctx
}

#[test]
fn locked_with_no_hold_its_keys_go_nowhere() {
    let mut ctx = locked_without_a_hold();
    key_down(&mut ctx, KEY_X, JUST_WORKS);
    key_up(&mut ctx, KEY_X, JUST_WORKS);
    key_down(&mut ctx, KEY_X, JUST_WORKS);
    let sent = out();
    assert_eq!(events(&sent), [], "{sent:?}");
    assert_eq!(notices(&sent), [SHELL], "told once");
    key_down(&mut ctx, KEY_X, PASSKEY);
    assert_eq!(events(&out()), [(SHELL, KEY_X)], "an authenticated keyboard types at the lock screen");
}

#[test]
fn unlocked_the_just_works_keyboard_types_again() {
    let mut ctx = locked_without_a_hold();
    ctx.session_locked = false;
    ctx.unlocked_ms = None;
    key_down(&mut ctx, KEY_X, JUST_WORKS);
    assert_eq!(events(&out()), [(A, KEY_X)]);
}
