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

//! When a commit is paced to the copy: never before the window showed its
//! the commit of the client, by a run of frames with no spare, at GIVE_BACK_MS with
//! one, and never sooner with a spare than without.

use crate::wayland_pinned::{gives_back, paced, run, GIVE_BACK_MS, IDLE_MS, RUN_FRAMES, RUN_MS};

#[test]
fn a_window_that_showed_no_commit_of_its_client_is_never_paced() {
    for now in [0, 1_000, u64::MAX] {
        for spare in [false, true] {
            for r in [0, 1, RUN_FRAMES, u32::MAX] {
                assert!(!paced(None, None, r, now, spare), "nothing committed to it yet");
            }
        }
    }
}

#[test]
fn a_run_counts_the_commits_in_a_row_each_sooner_than_run_ms_after_the_last() {
    assert_eq!(run(0, None, 1_000), 0, "no commit before it");
    assert_eq!(run(4, None, 1_000), 0);
    assert_eq!(run(0, Some(1_000), 1_016), 1);
    assert_eq!(run(2, Some(1_000), 1_000 + RUN_MS - 1), 3);
    assert_eq!(run(7, Some(1_000), 1_000 + RUN_MS), 0, "as long ago: a new start");
    assert_eq!(run(7, Some(1_000), u64::MAX), 0);
    assert_eq!(run(0, Some(5_000), 1_000), 1, "a clock read before the last commit is no wait");
    assert_eq!(run(u32::MAX, Some(1_000), 1_001), u32::MAX, "never wraps");
}

#[test]
fn a_client_with_no_spare_is_pinned_only_by_a_run_of_frames() {
    const _: () = assert!(RUN_FRAMES >= 2, "foot's two commits for a key are no run");
    for last in [(Some(1_000), None), (None, Some(1_000)), (Some(1_000), Some(1_000))] {
        let (idle_back, own_last) = last;
        for r in 0..RUN_FRAMES {
            assert!(paced(idle_back, own_last, r, 1_016, false), "{last:?} {r}: copied, its box");
        }
        for r in [RUN_FRAMES, RUN_FRAMES + 1, u32::MAX] {
            assert!(!paced(idle_back, own_last, r, 1_016, false), "{last:?} {r}: pinned");
        }
    }
}

#[test]
fn a_client_with_a_spare_is_paced_only_at_give_back_ms_whatever_its_run() {
    for r in [0, 1, RUN_FRAMES, u32::MAX] {
        for (i, o) in [(Some(1_000), None), (None, Some(1_000)), (Some(1_000), Some(1_000))] {
            assert!(!paced(i, o, r, 1_000 + IDLE_MS, true), "its pin kept: it draws in its spare");
            assert!(!paced(i, o, r, 1_000 + GIVE_BACK_MS - 1, true));
            assert!(paced(i, o, r, 1_000 + GIVE_BACK_MS, true), "given back by then: copied");
            assert!(!paced(i, o, r, 500, true), "a clock read before the last commit is no wait");
        }
    }
    for (last, now) in [(0, 0), (1_000, 1_999), (1_000, 2_000), (5_000, 1_000), (0, u64::MAX)] {
        assert_eq!(paced(None, Some(last), 0, now, true), gives_back(last, now, true));
    }
}

#[test]
fn a_commit_is_never_paced_sooner_with_a_spare_than_without() {
    let at = [None, Some(0), Some(1_000), Some(5_000)];
    for idle_back in at {
        for own_last in at {
            for now in [0, 1_016, 1_099, 1_100, 1_250, 1_999, 2_000, u64::MAX] {
                let r = run(0, own_last.or(idle_back), now);
                if paced(idle_back, own_last, r, now, true) {
                    assert!(
                        paced(idle_back, own_last, r, now, false),
                        "{idle_back:?} {own_last:?} {now}"
                    );
                }
            }
        }
    }
}
