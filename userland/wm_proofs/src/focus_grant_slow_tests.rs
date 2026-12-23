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

//! A grant for an app about to start, on a slow machine: its instance must
//! start within GRANT_MS of the grant, and may then take as long as the shell
//! follows a launch (STARTING_OPEN_MS) to open its window focused. A Terminal
//! on one core under emulation reaches its first window after more than
//! GRANT_MS; with the grant gone by then it opened unfocused, and the keys
//! typed into it went to the window behind.

use super::focus_grant_rig::{app, may, APP, SHELL, T};
use crate::focus::focus_grant::{Grants, Target, GRANT_MS, STARTING_OPEN_MS};

fn starting() -> Grants {
    let mut g = Grants::new();
    g.offer(Target::starting(b"app.terminal").unwrap(), T);
    g
}

#[test]
fn a_slow_starter_opens_focused_until_the_launch_deadline() {
    let terminal = app(APP, T + 300, SHELL, b"app.terminal");
    for (late, good) in
        [(GRANT_MS + 1, true), (STARTING_OPEN_MS, true), (STARTING_OPEN_MS + 1, false)]
    {
        assert_eq!(
            may(terminal, &mut starting(), T + late),
            good,
            "its window {late} ms after the grant"
        );
    }
}

#[test]
fn the_instance_must_start_within_grant_ms_of_the_grant() {
    for (start, good) in [(GRANT_MS, true), (GRANT_MS + 1, false)] {
        let instance = app(APP, T + start, SHELL, b"app.terminal");
        assert_eq!(may(instance, &mut starting(), T + 5_000), good, "started {start} ms after");
    }
}

#[test]
fn a_running_app_keeps_grant_ms_to_open() {
    let mut g = Grants::new();
    g.offer(Target::Running { group: APP, started_ms: T - 5 }, T);
    assert!(!may(app(APP, T - 5, SHELL, b"app.files"), &mut g, T + GRANT_MS + 1));
}

#[test]
fn a_slow_grant_is_still_used_once() {
    let mut g = starting();
    let terminal = app(APP, T + 300, SHELL, b"app.terminal");
    assert!(may(terminal, &mut g, T + 9_000));
    let second = app(APP + 1, T + 400, SHELL, b"app.terminal");
    assert!(!may(second, &mut g, T + 9_500), "the grant was used");
}
