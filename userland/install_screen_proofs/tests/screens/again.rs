// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A job says how it ended itself. What the one before it said, about
//! another disk, is gone once it starts.

use install_screen_proofs::install::event::on_event;
use install_screen_proofs::install::job::start;
use install_screen_proofs::install::state::{Screen, State};
use nonos_app_skeleton::{InputEvent, InputKind, KEY_ENTER};
use nonos_blk_client::Contents;
use nonos_brand::screen::theme::REFUSED;

use crate::cases::{cases, full_frame};
use crate::plans::planned;

pub fn case(name: &str) -> State {
    (cases().find(|c| c.name == name).expect(name).make)()
}

/// The key `code` pressed.
pub fn press(s: &mut State, code: u32) {
    let (kind, flags) = (InputKind::KeyDown, 0);
    let (x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0);
    on_event(s, InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns });
}

/// The word of the disk typed, and Enter.
fn confirm(s: &mut State) {
    s.typed = s.disks[s.selected].confirm_word().into_bytes();
    press(s, KEY_ENTER);
}

/// A removal that fails on one disk after a write stopped on another shows
/// what it shows with nothing before it.
#[test]
fn a_failed_removal_says_nothing_of_the_write_before() {
    let failed = |before: State| {
        let mut s = State { outcome: before.outcome, notice: before.notice, ..case("06_remove") };
        // Its driver went away after it was checked.
        (s.selected, s.disks[1].device) = (1, None);
        confirm(&mut s);
        assert!(s.screen == Screen::Failed && s.outcome.is_none());
        assert_eq!(s.notice.as_deref(), Some("this disk has no working driver"));
        let px = full_frame(&s, 1280, 720, None).px;
        assert!(!px.contains(&REFUSED), "no write was sent");
        px
    };
    assert!(failed(case("11_stopped")) == failed(case("06_remove")));
}

/// A write that starts after a failure carries none of it to its end.
#[test]
fn a_write_after_a_failure_starts_clean() {
    let mut s = State { screen: Screen::Confirm, ..case("11_stopped") };
    s.notice = Some("an old reason".into());
    planned(&mut s);
    assert_eq!(s.disks[0].contents, Contents::OtherGpt);
    assert!(start(&mut s) == Ok(Screen::Writing));
    assert!(s.outcome.is_none() && s.notice.is_none() && s.job.is_some());
}
