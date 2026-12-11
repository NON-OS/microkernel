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
//! The grant of the shell (capsule_wm focus/focus_grant.rs): taken once by the
//! process it names, gone after 2 s on the clock of the process table, refused to
//! another process, to a later process given the same pid, and to a time
//! read before it.

use super::focus_grant_rig::{app, may, APP, HOLDER, SHELL, T};
use crate::focus::{may_take, Asker, Grants, Holder, Target};

#[test]
fn a_granted_app_takes_focus_once() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(may(app(APP, 1_000, 1, b"app.files"), &mut g, T + 50));
    assert!(!may(app(APP, 1_000, 1, b"app.files"), &mut g, T + 60), "a used grant is gone");
}

#[test]
fn an_expired_grant_is_refused_and_dropped() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(app(APP, 1_000, 1, b"app.files"), &mut g, T + 2_001));
    assert!(!may(app(APP, 1_000, 1, b"app.files"), &mut g, T + 10), "dropped, not kept");
}

#[test]
fn a_time_read_before_the_grant_does_not_take_it() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(app(APP, 1_000, 1, b"app.files"), &mut g, T - 1));
    let unread = Asker { now_ms: None, ..app(APP, 1_000, 1, b"app.files") };
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may_take(Holder::Is(HOLDER), Some(SHELL), &unread, &mut g), "no clock, no grant");
}

#[test]
fn a_grant_for_another_process_is_refused_and_kept_for_its_own() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(app(APP + 1, 1_000, 1, b"app.evil"), &mut g, T + 10));
    assert!(may(app(APP, 1_000, 1, b"app.files"), &mut g, T + 20));
}

#[test]
fn a_pid_reused_by_a_later_process_does_not_match() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    assert!(!may(app(APP, T + 5, 1, b"app.evil"), &mut g, T + 10));
}

#[test]
fn a_new_grant_replaces_the_last() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: 1_000 }, T);
    g.offer(Target::Running { group: APP + 1, started_ms: 2_000 }, T + 1);
    assert!(!may(app(APP, 1_000, 1, b"app.files"), &mut g, T + 10));
    assert!(may(app(APP + 1, 2_000, 1, b"app.music"), &mut g, T + 20));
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
        assert_eq!(may(app(APP, started, 1, name), &mut g, T + 400), ok, "{name:?} at {started}");
    }
    assert!(Target::starting(b"").is_none());
    assert!(Target::starting(&[b'a'; 25]).is_none());
}

#[test]
fn an_open_another_process_asked_for_is_granted_only_on_the_holder_s_pass_once() {
    let mut g = Grants::new();
    let target = Target::Running { group: APP, started_ms: 1_000 };
    // A background app open-with: no pass, no grant.
    assert!(!g.offer_passed(target, T));
    assert!(!may(app(APP, 1_000, 1, b"app.editor"), &mut g, T + 10));
    // The holder (the Terminal the person types in) passed: one grant.
    g.pass(T);
    assert!(g.offer_passed(target, T + 100));
    assert!(may(app(APP, 1_000, 1, b"app.editor"), &mut g, T + 150));
    // The pass was used: a second open on it is refused.
    assert!(!g.offer_passed(target, T + 200), "a pass used twice");
}

#[test]
fn a_pass_older_than_two_seconds_or_from_a_later_clock_reading_is_refused() {
    let mut g = Grants::new();
    let target = Target::Running { group: APP, started_ms: 1_000 };
    g.pass(T);
    assert!(!g.offer_passed(target, T + 2_001));
    g.pass(T);
    assert!(!g.offer_passed(target, T - 1), "the grant read before the pass");
}
