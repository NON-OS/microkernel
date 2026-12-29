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

//! The shell tells the keyring the screen locked again each tick until the
//! keyring says so, and stops once the screen is open again.

use crate::shell_frames::shell_lock::shut_rule::{shut_step, Shut};

#[test]
fn a_lock_the_keyring_was_not_told_of_is_told_again_while_it_covers() {
    assert_eq!(shut_step(true, true), Shut::Ask);
    assert_eq!(shut_step(true, false), Shut::Drop, "a late shut would take what the unlock opened");
    assert_eq!(shut_step(false, true), Shut::Idle);
    assert_eq!(shut_step(false, false), Shut::Idle);
}

#[test]
fn the_shell_asks_before_anything_else_each_tick_and_sets_it_due_on_every_lock() {
    let tick = include_str!("../../../../capsule_desktop_shell/src/server/lock/tick.rs");
    let body = &tick[tick.find("pub fn tick(").unwrap()..];
    let shut = body.find("shut_step(").unwrap();
    for later in ["due_write()", "start::refresh(ctx)"] {
        assert!(shut < body.find(later).unwrap(), "{later} comes before the shut");
    }
    let cover = include_str!("../../../../capsule_desktop_shell/src/server/lock/mod.rs");
    let cover = &cover[cover.find("pub(crate) fn cover(").unwrap()..];
    let cover = &cover[..cover.find("\n}\n").unwrap()];
    assert!(cover.contains("ctx.lock.shut_due = true;") && cover.contains("shut(ctx);"));
    let shut_fn = include_str!("../../../../capsule_desktop_shell/src/server/lock/mod.rs");
    let shut_fn = &shut_fn[shut_fn.find("pub(super) fn shut(").unwrap()..];
    let shut_fn = &shut_fn[..shut_fn.find("\n}\n").unwrap()];
    assert!(
        shut_fn.contains("Some((0, _))") && shut_fn.contains("shut_due = false"),
        "due goes only on an answer of 0"
    );
}
