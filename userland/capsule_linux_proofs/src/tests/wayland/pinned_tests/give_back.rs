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

//! When a pinned buffer is its client again: a window idle for IDLE_MS gives
//! it back, later with a spare, and a buffer let go, refused or waited out.

use crate::wayland_pinned::{given_back, gives_back, idle, GIVE_BACK_MS, IDLE_MS};

#[test]
fn a_window_is_idle_once_it_showed_one_buffer_for_idle_ms() {
    assert!(!idle(1_000, 1_000));
    assert!(!idle(1_000, 1_000 + IDLE_MS - 1));
    assert!(idle(1_000, 1_000 + IDLE_MS));
    assert!(!idle(5_000, 1_000), "a clock read before the show is no wait");
    assert!(idle(0, u64::MAX));
}

#[test]
fn an_idle_window_gives_its_buffer_back_at_idle_with_no_spare_and_later_with_one() {
    assert!(gives_back(1_000, 1_000 + IDLE_MS, false));
    assert!(!gives_back(1_000, 1_000 + IDLE_MS, true), "a spare to draw in: kept");
    assert!(!gives_back(1_000, 1_000 + GIVE_BACK_MS - 1, true), "kept up to GIVE_BACK_MS");
    assert!(gives_back(1_000, 1_000 + GIVE_BACK_MS, true), "then given back all the same");
    assert!(gives_back(1_000, u64::MAX, true));
    assert!(!gives_back(1_000, 1_000 + IDLE_MS - 1, false), "not idle yet");
    for (since, now) in [(0, 0), (1_000, 1_249), (1_000, 1_250), (5_000, 1_000), (0, u64::MAX)] {
        assert_eq!(gives_back(since, now, false), idle(since, now));
        assert_eq!(gives_back(since, now, true), now.saturating_sub(since) >= GIVE_BACK_MS);
        assert!(!gives_back(since, now, true) || gives_back(since, now, false), "never sooner");
    }
}

#[test]
fn a_buffer_is_given_back_once_let_go_refused_or_waited_out() {
    assert!(!given_back(7, 7, 0), "still drawn");
    assert!(given_back(7, 8, 0), "its count moved");
    assert!(given_back(u32::MAX, 0, 0), "and wrapped");
    assert!(given_back(7, -22, 0), "the kernel has no such surface");
    assert!(!given_back(7, 7, GIVE_BACK_MS - 1));
    assert!(given_back(7, 7, GIVE_BACK_MS), "waited out");
}
