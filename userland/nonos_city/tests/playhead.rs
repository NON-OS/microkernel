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
//! The playhead: live shows the end; a seek holds a moment and the end is
//! live again; play runs at its speed from where it was held and settles to
//! live when it reaches the end; nothing shows before the tape starts. For a
//! live log the clock is the end; for a recording the end stands still.

use nonos_city::recorder::{Bounds, Playhead, SPEEDS};

fn live(clock: u64, first: u64) -> Bounds {
    Bounds { clock, first, end: clock }
}

#[test]
fn seeking_holds_and_the_end_is_live() {
    let mut p = Playhead::Live;
    assert_eq!(p.moment(live(10_000, 0)), 10_000);
    p.seek(-4_000, live(10_000, 0));
    assert_eq!(p, Playhead::Held { at: 6_000 });
    assert_eq!(p.moment(live(12_000, 0)), 6_000, "held while time goes on");
    p.seek(-9_000, live(12_000, 500));
    assert_eq!(p.moment(live(12_000, 500)), 500, "not before the tape starts");
    p.seek(60_000, live(12_000, 500));
    assert_eq!(p, Playhead::Live);
}

#[test]
fn play_runs_at_its_speed_and_settles_to_live() {
    let mut p = Playhead::Held { at: 1_000 };
    p.play_pause(live(5_000, 0));
    assert_eq!(p.moment(live(5_500, 0)), 1_500);
    p.speed(true, live(5_500, 0));
    assert_eq!(p.moment(live(6_500, 0)), 1_500 + 1_000 * SPEEDS[1]);
    p.speed(true, live(6_500, 0));
    p.speed(false, live(6_500, 0));
    assert_eq!(p.moment(live(6_500, 0)), 5_500);
    p.settle(live(6_600, 0));
    assert!(matches!(p, Playhead::Playing { .. }));
    p.settle(live(8_000, 0));
    assert_eq!(p, Playhead::Live);
    p.play_pause(live(9_000, 0));
    assert_eq!(p, Playhead::Held { at: 9_000 }, "live has nothing ahead to play");
}

#[test]
fn a_recording_plays_to_its_last_record_and_stops_there() {
    let rec = |clock| Bounds { clock, first: 100, end: 4_000 };
    let mut p = Playhead::Held { at: 100 };
    p.play_pause(rec(50_000));
    assert_eq!(p.moment(rec(52_000)), 2_100, "the clock drives, the end stands");
    assert_eq!(p.moment(rec(90_000)), 4_000);
    p.settle(rec(90_000));
    assert_eq!(p, Playhead::Live);
    assert_eq!(p.moment(rec(99_000)), 4_000);
}
