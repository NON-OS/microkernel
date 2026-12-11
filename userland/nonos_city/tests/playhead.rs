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
//! The playhead: live shows the present; a seek holds a moment and past the
//! present is live again; play runs at its speed from where it was held and
//! settles to live when it catches up; nothing shows before the tape starts.

use nonos_city::recorder::{Playhead, SPEEDS};

#[test]
fn seeking_holds_and_the_present_is_live() {
    let mut p = Playhead::Live;
    assert_eq!(p.moment(10_000, 0), 10_000);
    p.seek(-4_000, 10_000, 0);
    assert_eq!(p, Playhead::Held { at: 6_000 });
    assert_eq!(p.moment(12_000, 0), 6_000, "held while time goes on");
    p.seek(-9_000, 12_000, 500);
    assert_eq!(p.moment(12_000, 500), 500, "not before the tape starts");
    p.seek(60_000, 12_000, 500);
    assert_eq!(p, Playhead::Live);
}

#[test]
fn play_runs_at_its_speed_and_settles_to_live() {
    let mut p = Playhead::Held { at: 1_000 };
    p.play_pause(5_000, 0);
    assert_eq!(p.moment(5_500, 0), 1_500);
    p.speed(true, 5_500, 0);
    assert_eq!(p.moment(6_500, 0), 1_500 + 1_000 * SPEEDS[1]);
    p.speed(true, 6_500, 0);
    p.speed(false, 6_500, 0);
    assert_eq!(p.moment(6_500, 0), 5_500);
    p.settle(6_600);
    assert!(matches!(p, Playhead::Playing { .. }));
    p.settle(8_000);
    assert_eq!(p, Playhead::Live);
    p.play_pause(9_000, 0);
    assert_eq!(p, Playhead::Held { at: 9_000 }, "live has nothing ahead to play");
}
