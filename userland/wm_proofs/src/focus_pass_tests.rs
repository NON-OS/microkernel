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
//! The pass of the focus holder (capsule_wm focus/focus_grant.rs, OP_FOCUS_PASS):
//! the grant of the shell for an open another process asked for is held only when
//! that requester passed, still holds focus, and asks within 2 s, once.

use super::focus_grant_rig::{app, may, APP, HOLDER, SHELL, T};
use crate::focus::{Grants, Target};

#[test]
fn an_open_another_process_asked_for_is_granted_only_on_the_holder_s_pass_once() {
    let mut g = Grants::new();
    let target = Target::Running { group: APP, started_ms: 1_000 };
    let (terminal, holder) = (Some(HOLDER), Some(HOLDER));
    // A background app open-with: no pass, no grant.
    assert!(!g.offer_passed(target, T, Some(APP + 9), holder));
    assert!(!may(app(APP, 1_000, 1, b"app.editor"), &mut g, T + 10));
    // The Terminal, holding focus, passed, then asked: one grant.
    g.pass(HOLDER, T);
    assert!(g.offer_passed(target, T + 100, terminal, holder));
    assert!(may(app(APP, 1_000, 1, b"app.editor"), &mut g, T + 150));
    assert!(!g.offer_passed(target, T + 200, terminal, holder), "a pass used twice");
}

#[test]
fn another_process_s_request_between_the_pass_and_the_holder_s_own_is_refused() {
    let mut g = Grants::new();
    let target = Target::Running { group: APP, started_ms: 1_000 };
    g.pass(HOLDER, T);
    // A background app open-with reaches the shell first: refused, and the
    // pass is gone, so it cannot be tried again.
    assert!(!g.offer_passed(target, T + 50, Some(APP + 9), Some(HOLDER)));
    assert!(!g.offer_passed(target, T + 60, Some(HOLDER), Some(HOLDER)));
}

#[test]
fn a_pass_whose_passer_lost_focus_before_the_grant_is_refused() {
    let mut g = Grants::new();
    let target = Target::Running { group: APP, started_ms: 1_000 };
    g.pass(HOLDER, T);
    assert!(!g.offer_passed(target, T + 50, Some(HOLDER), Some(SHELL)));
    g.pass(HOLDER, T);
    assert!(!g.offer_passed(target, T + 50, Some(HOLDER), None), "nothing focused");
}

#[test]
fn a_pass_older_than_two_seconds_or_from_a_later_clock_reading_is_refused() {
    let mut g = Grants::new();
    let target = Target::Running { group: APP, started_ms: 1_000 };
    g.pass(HOLDER, T);
    assert!(!g.offer_passed(target, T + 2_001, Some(HOLDER), Some(HOLDER)));
    g.pass(HOLDER, T);
    assert!(!g.offer_passed(target, T - 1, Some(HOLDER), Some(HOLDER)), "read before the pass");
}
