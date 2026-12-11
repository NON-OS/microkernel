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

//! The tick grid of the frame loop (app_skeleton runner/tick_grid.rs): a 16 ms app
//! woken late keeps its 62 frames a second, and a long stall drops frames
//! rather than drawing them late.

use nonos_app_skeleton::runner::tick_grid::{due, left};

/// Runs the loop for `ms`: each wake comes `late` ms after the wait it asked
/// for, and each tick costs `paint` ms. Returns the ticks.
fn ticks(ms: i64, interval: i64, late: i64, paint: i64) -> Vec<i64> {
    let (mut now, mut last, mut out) = (0i64, None, Vec::new());
    while now < ms {
        if let Some(t) = due(last, now, interval) {
            last = Some(t);
            out.push(now);
            now += paint;
        }
        now += left(last, now, interval).max(1) + late;
    }
    out
}

#[test]
fn a_frame_paced_app_woken_late_keeps_its_rate() {
    for late in 0..=3 {
        let n = ticks(1000, 16, late, 5).len();
        assert!((62..=63).contains(&n), "late {late}: {n} ticks");
    }
}

#[test]
fn counting_from_the_wake_was_the_drift() {
    // The old rule, an interval after the wake: 17 ms frames.
    let (mut now, mut last, mut n) = (0i64, 0i64, 0);
    while now < 1000 {
        if now - last >= 16 {
            last = now;
            n += 1;
        }
        now = (now + (16 - (now - last)).max(1)) + 1;
    }
    assert!(n <= 59, "{n}");
}

#[test]
fn a_stall_restarts_the_grid_instead_of_catching_up() {
    assert_eq!(due(Some(0), 100, 16), Some(100));
    assert_eq!(due(Some(0), 31, 16), Some(16));
    assert_eq!(due(Some(0), 15, 16), None);
    assert_eq!(left(Some(16), 31, 16), 1);
}

#[test]
fn the_first_tick_and_a_clock_gone_back_tick_at_once() {
    assert_eq!(due(None, 7, 16), Some(7));
    assert_eq!(due(Some(50), 40, 16), Some(40));
    assert_eq!(left(None, 7, 16), 0);
    assert_eq!(left(Some(50), 40, 16), 0);
    assert_eq!(due(Some(5), 5, 0), Some(5));
}
