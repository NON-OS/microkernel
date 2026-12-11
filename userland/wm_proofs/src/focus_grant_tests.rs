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
//! Who takes keyboard focus without a press (capsule_wm focus/grant.rs and
//! focus/focus_grant.rs): a background app cannot; the app the shell granted
//! can, once; an expired, used, mismatched or pid-reused grant is refused.

use crate::focus::{may_take, Asker, Grants, Target};

const HOLDER: u32 = 40;
const SHELL: u32 = 7;
const APP: u32 = 55;
const T: u64 = 100_000;

fn app(group: u32, started_ms: u64, parent: u32, name: &[u8]) -> Asker {
    let mut a = Asker { group: Some(group), started_ms: Some(started_ms), parent_group: Some(parent), ..Asker::default() };
    a.name[..name.len()].copy_from_slice(name);
    a.name_len = name.len() as u8;
    a
}

fn may(a: &Asker, g: &mut Grants, now: u64) -> bool {
    may_take(Some(HOLDER), Some(SHELL), a, g, now)
}

#[test]
fn a_background_app_cannot_take_focus() {
    let mut g = Grants::new();
    assert!(!may(&app(APP, 1_000, 1, b"app.evil"), &mut g, T));
    // Gone from the table of the kernel: refused even with nothing focused.
    assert!(!may_take(None, Some(SHELL), &Asker::default(), &mut g, T));
}

#[test]
fn the_holder_the_shell_and_a_first_window_need_no_grant() {
    let mut g = Grants::new();
    assert!(may(&app(HOLDER, 1_000, 1, b"app.terminal"), &mut g, T));
    assert!(may(&app(SHELL, 1_000, 1, b"desktop_shell"), &mut g, T));
    assert!(may_take(None, Some(SHELL), &app(APP, 1_000, 1, b"app.files"), &mut g, T));
}

#[test]
fn a_granted_app_takes_focus_once() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    let a = app(APP, 1_000, 1, b"app.files");
    assert!(may(&a, &mut g, T + 50));
    assert!(!g.outstanding());
    assert!(!may(&a, &mut g, T + 60), "a used grant is gone");
}

#[test]
fn an_expired_grant_is_refused_and_dropped() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(&app(APP, 1_000, 1, b"app.files"), &mut g, T + 2_001));
    assert!(!g.outstanding());
}

#[test]
fn a_grant_for_another_process_is_refused_and_kept_for_its_own() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(&app(APP + 1, 1_000, 1, b"app.evil"), &mut g, T + 10));
    assert!(g.outstanding());
    assert!(may(&app(APP, 1_000, 1, b"app.files"), &mut g, T + 20));
}

#[test]
fn a_pid_reused_by_a_later_process_does_not_match() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(&app(APP, T + 5, 1, b"app.evil"), &mut g, T + 10));
}

#[test]
fn a_new_grant_replaces_the_last() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    g.offer(Target::Running { group: APP + 1, started_ms: 2_000 }, T + 1);
    assert!(!may(&app(APP, 1_000, 1, b"app.files"), &mut g, T + 10));
    assert!(may(&app(APP + 1, 2_000, 1, b"app.music"), &mut g, T + 20));
}

#[test]
fn a_starting_grant_names_an_instance_started_after_it() {
    let target = Target::starting(b"app.terminal").expect("a name that fits");
    for (name, started, ok) in [
        (&b"app.terminal"[..], T + 300, true),
        (b"app.terminal.2", T + 300, true),
        (b"app.terminal.", T + 300, false),
        (b"app.terminalx", T + 300, false),
        (b"app.terminal.2a", T + 300, false),
        (b"app.terminal", T - 1, false),
    ] {
        let mut g = Grants::new();
        g.offer(target, T);
        assert_eq!(may(&app(APP, started, 1, name), &mut g, T + 400), ok, "{name:?} at {started}");
    }
    assert!(Target::starting(b"").is_none());
    assert!(Target::starting(&[b'a'; 25]).is_none());
}

#[test]
fn a_tool_the_holder_just_started_opens_focused_and_an_old_one_does_not() {
    let mut g = Grants::new();
    assert!(may(&app(APP, T - 1_000, HOLDER, b"tool.qwen"), &mut g, T));
    assert!(!may(&app(APP, T - 6_000, HOLDER, b"tool.qwen"), &mut g, T));
    assert!(!may(&app(APP, T - 1_000, SHELL, b"app.files"), &mut g, T), "the shell grants");
}
