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

//! The hand of the focus holder (capsule_wm focus/focus_grant.rs, OP_FOCUS_HAND):
//! the keys go on to the running process it names only when it holds focus
//! and names another, once, within 2 s, and only to that process as it
//! started.

use super::focus_grant_rig::{app, may, APP, HOLDER, SHELL, T};
use crate::focus::{Grants, Target};

#[test]
fn the_holder_hands_the_keys_to_the_process_it_names_once() {
    let mut g = Grants::new();
    let files = Target::Running { group: APP, started_ms: 1_000 };
    assert!(g.hand(files, T, Some(HOLDER), Some(HOLDER)));
    assert!(!may(app(APP + 1, 1_000, 1, b"app.other"), &mut g, T + 10), "only the one named");
    assert!(g.hand(files, T, Some(HOLDER), Some(HOLDER)));
    assert!(
        !may(app(APP, 2_000, 1, b"app.file_manager"), &mut g, T + 10),
        "a later process of that pid"
    );
    assert!(g.hand(files, T, Some(HOLDER), Some(HOLDER)));
    assert!(may(app(APP, 1_000, 1, b"app.file_manager"), &mut g, T + 10));
    assert!(!may(app(APP, 1_000, 1, b"app.file_manager"), &mut g, T + 20), "once");
}

#[test]
fn only_the_holder_hands_and_never_to_itself_or_after_two_seconds() {
    let mut g = Grants::new();
    let files = Target::Running { group: APP, started_ms: 1_000 };
    assert!(!g.hand(files, T, Some(APP + 9), Some(HOLDER)), "a background app");
    assert!(!g.hand(files, T, None, Some(HOLDER)), "a pid the kernel no longer names");
    assert!(!g.hand(files, T, Some(HOLDER), None), "nothing focused");
    assert!(!g.hand(files, T, Some(SHELL), Some(HOLDER)));
    let me = Target::Running { group: HOLDER, started_ms: 1_000 };
    assert!(!g.hand(me, T, Some(HOLDER), Some(HOLDER)), "to itself");
    let starting = Target::starting(b"app.file_manager").unwrap();
    assert!(!g.hand(starting, T, Some(HOLDER), Some(HOLDER)), "only a running process");
    assert!(!may(app(APP, 1_000, 1, b"app.file_manager"), &mut g, T + 10), "nothing was held");
    assert!(g.hand(files, T, Some(HOLDER), Some(HOLDER)));
    assert!(!may(app(APP, 1_000, 1, b"app.file_manager"), &mut g, T + 2_001), "too late");
}
