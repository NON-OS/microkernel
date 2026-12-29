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

//! Setup's choice refuses software installed here: the window stops on it
//! and says in plain words where setup asks again, on a start that keeps
//! nothing, or where Settings asks it to, on one that keeps its answers. Only
//! setup changes the choice, and only at a start, so the window asks the
//! kernel again only when the person says so.

use crate::model::says::{NOT_ALLOWED, NOT_ALLOWED_KEPT};
use crate::model::screen::{screen, Screen};
use crate::model::start::{Phase, Start, EACCES, EVERY_MS};
use crate::start_tests::launch_at;

#[test]
fn on_a_start_that_keeps_nothing_it_says_setup_asks_again_and_how() {
    let mut s = Start::new();
    launch_at(&mut s, 0, EACCES);
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED));
    assert_eq!(screen(Some(&s)), Screen::Stopped(NOT_ALLOWED));
    assert!(!s.installing, "nothing is being installed");
    for said in ["Setup asks again at the next start", "Also software installed here"] {
        assert!(NOT_ALLOWED.contains(said), "{said}: {NOT_ALLOWED}");
    }
}

#[test]
fn on_a_computer_that_keeps_setups_answers_it_says_where_settings_asks_setup_again() {
    let mut s = Start::new();
    s.keeps = true;
    launch_at(&mut s, 0, EACCES);
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED_KEPT));
    let row = "Ask about installed software at the next start";
    for said in ["Settings, then Security", row, "Also software installed here"] {
        assert!(NOT_ALLOWED_KEPT.contains(said), "{said}: {NOT_ALLOWED_KEPT}");
    }
    let security = include_str!("../../capsule_settings/src/settings/schema/blocks/security.rs");
    assert!(security.contains(&format!("\"{row}\"")), "the row is where the window says");
    assert!(!NOT_ALLOWED_KEPT.contains("Setup asks again at the next start"));
}

#[test]
fn it_asks_the_kernel_again_only_on_the_persons_word() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, EACCES);
    for now in (at + EVERY_MS..at + 3_600_000).step_by(EVERY_MS as usize) {
        assert!(s.tick(now).launch.is_none(), "no try of its own at {now}");
    }
    assert_eq!(s.again_in(at + 3_600_000), None, "no countdown is shown");
    assert!(s.restart(), "Try again");
    let (_, again) = launch_at(&mut s, at + 3_600_000, EACCES);
    assert!(again - at - 3_600_000 <= EVERY_MS, "asked at once");
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED));
}
