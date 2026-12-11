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
//! Who takes keyboard focus without a press (capsule_wm focus/grant.rs): a
//! background app cannot, even with nothing focused; the holder, the shell,
//! the last holder and a tool the holder just started can.

use super::focus_grant_rig::{app, may, APP, HOLDER, SHELL, T};
use crate::focus::{may_take, Asker, Grants, Holder, Target};

#[test]
fn a_background_app_cannot_take_focus() {
    let mut g = Grants::new();
    assert!(!may(app(APP, 1_000, 1, b"app.evil"), &mut g, T));
    assert!(!may_take(Holder::Is(HOLDER), Some(SHELL), &Asker::default(), &mut g), "gone");
}

#[test]
fn with_nothing_focused_only_the_last_holder_the_shell_or_a_grant_take_it() {
    let mut g = Grants::new();
    let evil = Asker { now_ms: Some(T), ..app(APP, 1_000, 1, b"app.evil") };
    // Every window minimised: the keys are not open to anyone.
    assert!(!may_take(Holder::Was(Some(HOLDER)), Some(SHELL), &evil, &mut g));
    assert!(!may_take(Holder::Was(None), Some(SHELL), &evil, &mut g));
    let last = Asker { now_ms: Some(T), ..app(HOLDER, 1_000, 1, b"app.terminal") };
    assert!(may_take(Holder::Was(Some(HOLDER)), Some(SHELL), &last, &mut g));
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(may_take(Holder::Was(Some(HOLDER)), Some(SHELL), &evil, &mut g));
    // Before anything held focus, the first window opens focused.
    assert!(may_take(Holder::Never, Some(SHELL), &evil, &mut g));
}

#[test]
fn the_holder_and_the_shell_need_no_grant() {
    let mut g = Grants::new();
    assert!(may(app(HOLDER, 1_000, 1, b"app.terminal"), &mut g, T));
    assert!(may(app(SHELL, 1_000, 1, b"desktop_shell"), &mut g, T));
}

#[test]
fn a_tool_the_holder_just_started_opens_focused_and_an_old_one_does_not() {
    let mut g = Grants::new();
    assert!(may(app(APP, T - 1_000, HOLDER, b"tool.qwen"), &mut g, T));
    assert!(!may(app(APP, T - 6_000, HOLDER, b"tool.qwen"), &mut g, T));
    assert!(!may(app(APP, T - 1_000, SHELL, b"app.files"), &mut g, T), "the shell grants");
}
