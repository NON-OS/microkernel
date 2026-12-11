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

//! Over random boxes said: every pixel said is kept inside the one box round
//! them all, and moved and cut to the box shown each still holds what was said.

use std::collections::BTreeSet;

use super::{add_all, kept, named, pixels, Rng};
use crate::damage::Damage;
use crate::damage_boxes::{Boxes, Corners, MAX_BOXES};

#[test]
fn every_pixel_said_is_kept_and_every_box_lies_inside_the_one_round_them_all() {
    for seed in 0..3000u64 {
        let mut r = Rng(seed);
        let n = named(&mut r);
        let scale = 1 + r.next(2) as u32;
        let (b, d) = add_all(&n, scale);
        assert!(b.count() <= MAX_BOXES, "seed {seed}");
        let said: BTreeSet<(u32, u32)> = n
            .iter()
            .flat_map(|&n| Boxes::default().add(n, scale).iter().collect::<Vec<_>>())
            .flat_map(pixels)
            .collect();
        let kept = kept(&b);
        assert!(said.is_subset(&kept), "seed {seed}: a pixel said is in no box kept");
        match d {
            Damage::None => assert_eq!(b.count(), 0, "seed {seed}"),
            Damage::Rect(x0, y0, x1, y1) => {
                for (bx0, by0, bx1, by1) in b.iter() {
                    assert!(bx0 >= x0 && by0 >= y0 && bx1 <= x1 && by1 <= y1, "seed {seed}");
                    assert!(bx0 < bx1 && by0 < by1, "seed {seed}: an empty box kept");
                }
            }
            Damage::Whole => unreachable!("add never makes Whole"),
        }
    }
}

#[test]
fn moved_and_cut_to_the_box_shown_each_lies_inside_it_and_holds_what_was_said_there() {
    for seed in 0..2000u64 {
        let mut r = Rng(seed);
        let (b, _) = add_all(&named(&mut r), 1);
        let cut = (r.next(8) as u32, r.next(8) as u32);
        let (x0, y0) = (r.next(40) as u32, r.next(30) as u32);
        let bound = (x0, y0, x0 + 1 + r.next(40) as u32, y0 + 1 + r.next(30) as u32);
        let w = b.within(cut, bound);
        let inside =
            |&(x, y): &(u32, u32)| x >= bound.0 && y >= bound.1 && x < bound.2 && y < bound.3;
        let moved: BTreeSet<(u32, u32)> = kept(&b)
            .into_iter()
            .filter(|&(x, y)| x >= cut.0 && y >= cut.1)
            .map(|(x, y)| (x - cut.0, y - cut.1))
            .filter(inside)
            .collect();
        let got = kept(&w);
        assert!(got.iter().all(inside), "seed {seed}: a box past the box shown");
        assert_eq!(got, moved, "seed {seed}");
        assert_eq!(b.apart(cut, bound).is_some(), w.count() >= 2, "seed {seed}");
        let (areas, n) = w.areas();
        let back: Vec<Corners> =
            areas[..n].iter().map(|&(x, y, aw, ah)| (x, y, x + aw, y + ah)).collect();
        assert_eq!(back, w.iter().collect::<Vec<_>>(), "seed {seed}");
    }
}
