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

//! The edges of a focus grant (focus/focus_grant.rs): a name of NAME_MAX
//! bytes is a name; a grant or a pass is good for GRANT_MS to the
//! millisecond, and from the moment it is made; an instance started the
//! moment its grant was issued is the one it names; and a child of the
//! holder may take focus for SPAWN_GRACE_MS after it starts, to the
//! millisecond.

use super::focus_grant_rig::{app, may, APP, HOLDER, SHELL, T};
use crate::focus::focus_grant::{Grants, Target, GRANT_MS, NAME_MAX};
use crate::focus::grant::SPAWN_GRACE_MS;

const LONGEST: [u8; NAME_MAX] = [b'a'; NAME_MAX];

#[test]
fn a_name_of_name_max_bytes_is_a_name() {
    assert!(Target::starting(&LONGEST).is_some());
    assert!(Target::starting(&[b'a'; NAME_MAX + 1]).is_none());
    let mut g = Grants::new();
    g.offer(Target::starting(&LONGEST).unwrap(), T);
    assert!(g.take(&app(APP, T, SHELL, &LONGEST), T), "and its instance takes it");
}

#[test]
fn a_grant_is_good_for_grant_ms_to_the_millisecond() {
    let running = Target::Running { group: APP, started_ms: T - 5 };
    let asker = app(APP, T - 5, SHELL, b"app.files");
    for (late, good) in [(0, true), (GRANT_MS, true), (GRANT_MS + 1, false)] {
        let mut g = Grants::new();
        g.offer(running, T);
        assert_eq!(g.take(&asker, T + late), good, "{late} ms after");
    }
}

#[test]
fn an_instance_started_when_its_grant_was_issued_is_the_one() {
    let starting = Target::starting(b"app.files").unwrap();
    for (start, good) in [(T, true), (T - 1, false)] {
        let mut g = Grants::new();
        g.offer(starting, T);
        assert_eq!(g.take(&app(APP, start, SHELL, b"app.files"), T + 10), good, "at {start}");
    }
}

#[test]
fn a_pass_is_good_from_the_moment_made_for_grant_ms() {
    let running = Target::Running { group: APP, started_ms: T };
    for (late, good) in [(0, true), (GRANT_MS, true), (GRANT_MS + 1, false)] {
        let mut g = Grants::new();
        g.pass(40, T);
        assert_eq!(g.offer_passed(running, T + late, Some(40), Some(40)), good, "{late} ms after");
    }
    let mut g = Grants::new();
    g.pass(40, T);
    assert!(!g.offer_passed(running, T - 1, Some(40), Some(40)), "a pass from the future");
}

#[test]
fn a_child_of_the_holder_may_take_focus_for_the_grace_to_the_millisecond() {
    for (late, good) in [(0, true), (SPAWN_GRACE_MS, true), (SPAWN_GRACE_MS + 1, false)] {
        let child = app(APP, T, HOLDER, b"tool.ls");
        assert_eq!(may(child, &mut Grants::new(), T + late), good, "{late} ms after it started");
    }
}
