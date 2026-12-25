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

//! A program's share of commits (state/flood.rs): PER_WINDOW drawn as asked
//! in WINDOW_MS; past it the first in each pass damages the program's
//! windows whole and the rest of that pass are passed; the count starts
//! again each window. Only the program that floods is cut short; one the
//! table has no room for never is, nor one that keeps to its share.

use crate::flood::{Commit, Flood, PER_WINDOW, SHOWN_MS, WINDOW_MS};

#[test]
fn past_its_share_each_pass_draws_it_whole_once_and_passes_the_rest() {
    let mut f = Flood::default();
    for i in 0..PER_WINDOW {
        assert_eq!(f.commit(7, 100), Commit::Take, "commit {i}");
        assert!(!f.dropping(7));
    }
    assert_eq!(f.commit(7, 100), Commit::Whole);
    assert!(f.dropping(7));
    for _ in 0..5000 {
        assert_eq!(f.commit(7, 100), Commit::Drop);
    }
    // The pass's frame shows it whole; still past its share, the next pass
    // draws it whole again, so what it drew after that frame is not lost.
    f.frame_done();
    assert!(!f.dropping(7));
    assert_eq!(f.commit(7, 150), Commit::Whole);
    assert_eq!(f.commit(7, 150), Commit::Drop);
    f.frame_done();
    // A new window: its share again.
    assert_eq!(f.commit(7, 100 + WINDOW_MS), Commit::Take);
}

#[test]
fn a_program_that_keeps_to_its_share_is_never_cut_short_or_told_of() {
    let mut f = Flood::default();
    for w in 0..50 {
        for i in 0..PER_WINDOW {
            let t = w * WINDOW_MS + i as i64 % WINDOW_MS;
            assert_eq!(f.commit(9, t), Commit::Take, "window {w} commit {i}");
            if i % 16 == 15 {
                f.frame_done();
            }
        }
        assert!(!f.flooding(9, (w + 1) * WINDOW_MS));
    }
}

#[test]
fn a_program_past_its_share_is_told_of_for_shown_ms_after_its_last_commit_past_it() {
    let mut f = Flood::default();
    for _ in 0..=PER_WINDOW {
        f.commit(7, 1_000);
    }
    f.frame_done();
    assert!(f.flooding(7, 1_000));
    assert!(f.flooding(7, 1_000 + SHOWN_MS - 1));
    assert!(!f.flooding(7, 1_000 + SHOWN_MS));
    for _ in 0..=PER_WINDOW + 3 {
        f.commit(7, 5_000);
    }
    assert!(f.flooding(7, 5_000 + SHOWN_MS - 1));
}

#[test]
fn one_program_flooding_cuts_no_other_short() {
    let mut f = Flood::default();
    for _ in 0..10_000 {
        f.commit(7, 5);
    }
    for _ in 0..PER_WINDOW {
        assert_eq!(f.commit(8, 5), Commit::Take);
    }
    assert!(!f.dropping(8) && !f.flooding(8, 5));
    assert_eq!(f.commit(0, 5), Commit::Take, "no sender is never counted");
    assert!(!f.dropping(0) && !f.flooding(0, 5));
}

#[test]
fn a_program_the_table_has_no_room_for_is_never_cut_short() {
    let mut f = Flood::default();
    for pid in 1..=16 {
        f.commit(pid, 5);
    }
    for _ in 0..10 * PER_WINDOW {
        assert_eq!(f.commit(99, 5), Commit::Take);
    }
    assert!(!f.dropping(99));
    // Once their window is over, a quiet one's place is taken.
    let later = 5 + WINDOW_MS;
    for _ in 0..PER_WINDOW {
        f.commit(99, later);
    }
    assert_eq!(f.commit(99, later), Commit::Whole);
}

#[test]
fn a_flood_still_told_of_keeps_its_place_in_the_table() {
    let mut f = Flood::default();
    for _ in 0..=PER_WINDOW {
        f.commit(1, 10);
    }
    f.frame_done();
    // Newcomers, each quiet a window later, more than the table holds,
    // all while its note is up.
    let last = 10 + SHOWN_MS - WINDOW_MS;
    let mut t = 10;
    for pid in 2.. {
        t += WINDOW_MS;
        if t > last {
            assert!(pid > 16, "more newcomers than room");
            break;
        }
        f.commit(pid, t);
    }
    assert!(f.flooding(1, last), "not forgotten for newcomers while its note is up");
}

#[test]
fn a_clock_that_went_back_starts_the_count_again() {
    let mut f = Flood::default();
    for _ in 0..PER_WINDOW {
        f.commit(7, 10_000);
    }
    assert_eq!(f.commit(7, 9_000), Commit::Take);
}
