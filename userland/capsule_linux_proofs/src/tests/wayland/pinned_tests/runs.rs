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

//! Commits in time as clients make them: keys typed or drawn in two commits
//! are never pinned, and a run of frames is pinned from its RUN_FRAMES-th.

use crate::wayland_pinned::{idle, paced, run, GIVE_BACK_MS, IDLE_MS, RUN_FRAMES, RUN_MS};

/// Each commit of a client with no spare at `times`, in order, on a window
/// that showed its first commit by the copy at 0: whether it was pinned.
fn pinned_at(times: &[u64]) -> alloc::vec::Vec<bool> {
    let (mut last, mut r, mut out) = (Some(0u64), 0u32, alloc::vec::Vec::new());
    for &t in times {
        r = run(r, last, t);
        let pin = !paced(None, last, r, t, false);
        out.push(pin);
        // Pinned, the window no longer shows its own buffers.
        (last, r) = if pin { (None, 0) } else { (Some(t), r) };
    }
    out
}

#[test]
fn keys_drawn_in_two_commits_each_are_never_pinned() {
    // foot on a guest: each key a commit and another 30 to 80 ms after it.
    let keys = [2_000, 2_032, 4_000, 4_078, 6_000, 6_031, 8_000, 8_040];
    assert!(pinned_at(&keys).iter().all(|p| !p), "{:?}", pinned_at(&keys));
    let typed = [2_000, 2_200, 2_400, 2_650, 2_900];
    assert!(pinned_at(&typed).iter().all(|p| !p), "a person's pace: each copied");
}

#[test]
fn a_run_of_frames_is_pinned_from_its_run_frames_th_quick_commit() {
    let frames: alloc::vec::Vec<u64> = (1..=10).map(|n| 5_000 + 16 * n).collect();
    let shown = pinned_at(&frames);
    // The first is 5 s after the last: a new start; then each 16 ms on.
    let first = shown.iter().position(|p| *p).expect("a run is pinned");
    assert_eq!(first, RUN_FRAMES as usize, "{shown:?}");
    assert!(shown[..first].iter().all(|p| !p));
}

#[test]
fn keys_typed_at_a_person_s_pace_come_after_run_ms_and_before_idle_ms() {
    const _: () = assert!(RUN_MS < IDLE_MS && IDLE_MS < GIVE_BACK_MS);
    for gap in [RUN_MS, 150, 200, IDLE_MS - 1] {
        assert_eq!(run(2, Some(1_000), 1_000 + gap), 0, "{gap} ms: no run");
        assert!(paced(Some(1_000), None, 0, 1_000 + gap, false), "{gap} ms: copied, its box");
        assert!(!idle(1_000, 1_000 + gap), "{gap} ms: sooner than the give-back");
    }
}
