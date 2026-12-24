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

//! The fill of the mark: a part for each step the title is about, cyan only
//! for a proven one, and never whole while one is not.

use crate::boots::*;
use crate::proofs::judge::facts::{Facts, Keeper, Keys, Rollback};
use crate::proofs::judge::share::{Part, Share};
use crate::proofs::judge::signed::Signed;
use crate::proofs::judge::state::State;

fn share(f: &Facts, s: &Signed) -> Share {
    judged(f, s).verdict.share
}

/// The ring of the toolkit divides a quarter by its slope, which is off the
/// angle by up to eleven thousandths of a turn.
const SLOPE: u32 = 12;

/// How many of a ring of points lie in `part`, in thousandths.
fn drawn(s: &Share, part: Part) -> u32 {
    let ring = (0..4000).map(|i| f64::from(i) * std::f64::consts::TAU / 4000.0 + 0.0001);
    let at = |a: f64| s.part((a.sin() * 30_000.0) as i32, (-a.cos() * 30_000.0) as i32);
    ring.filter(|&a| at(a) == part).count() as u32 / 4
}

#[test]
fn a_boot_without_a_rollback_floor_leaves_its_part_dark() {
    assert_eq!(share(&good(), &signed()), Share { proven: 7, failed: 0, of: 7 });
    let open =
        Rollback::Checked { keeper: Keeper::Nobody, index: 14, floor: 0, keys: Keys::Release };
    let s = share(&Facts { rollback: Some(open), ..good() }, &signed());
    assert_eq!(s, Share { proven: 6, failed: 0, of: 7 });
    assert!(drawn(&s, Part::Proven).abs_diff(857) <= SLOPE);
    assert!(drawn(&s, Part::Dark).abs_diff(143) <= SLOPE);
}

#[test]
fn the_share_counts_the_steps_of_the_title_and_no_fact() {
    for signed in [signed(), Signed::Refused, Signed::Malformed] {
        let b = judged(&good(), &signed);
        let steps: Vec<_> = b.chain.iter().chain(b.facts.first()).collect();
        let count = |state| steps.iter().filter(|s| s.state == state).count() as u32;
        let want = Share { proven: count(State::Proven), failed: count(State::Failed), of: 7 };
        assert_eq!(b.verdict.share, want);
    }
}

#[test]
fn each_part_takes_its_share_of_the_turn_and_no_more() {
    for proven in 0..=7 {
        for failed in 0..=7 - proven {
            let s = Share { proven, failed, of: 7 };
            for (n, part) in
                [(proven, Part::Proven), (failed, Part::Failed), (7 - proven - failed, Part::Dark)]
            {
                let (is, want) = (drawn(&s, part), n * 1000 / 7);
                assert_eq!(is == 0, n == 0, "{s:?} {part:?}");
                assert!(is.abs_diff(want) <= 2 * SLOPE, "{s:?} {part:?}: {is} for {want}");
            }
        }
    }
}

#[test]
fn the_fill_starts_at_twelve_and_goes_with_the_clock() {
    let s = Share { proven: 1, failed: 1, of: 4 };
    let corners = [(9, -9), (9, 9), (-9, 9), (-9, -9)].map(|(x, y)| s.part(x, y));
    assert_eq!(corners, [Part::Proven, Part::Failed, Part::Dark, Part::Dark]);
}

#[test]
fn before_the_first_reading_the_mark_is_dark() {
    let none = Share::default();
    assert_eq!(drawn(&none, Part::Dark), 1000);
}
