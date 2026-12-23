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

//! The two edges of the damage set the frame loop reads: whether anything is
//! damaged, which decides whether a frame was drawn and when the next is
//! paced (server/runner/drain.rs), and the fold of two rectangles whose box
//! costs exactly `SLACK` pixels more than the two apart.

use crate::damage::{DamageAccumulator, Rect};

/// `rect::SLACK`, private to the damage module: the pixels a fold may add.
const SLACK: u64 = 64 * 64;

/// Each rectangle drained, as x, y, width and height.
fn drained(acc: &mut DamageAccumulator) -> Vec<(u32, u32, u32, u32)> {
    let mut out = Vec::new();
    while let Some(r) = acc.drain() {
        out.push((r.x, r.y, r.width, r.height));
    }
    out
}

#[test]
fn the_set_is_empty_until_damaged_and_again_once_drained() {
    let mut acc = DamageAccumulator::new();
    assert!(acc.is_empty(), "a new set");
    acc.accumulate(Rect { x: 0, y: 0, width: 0, height: 9 });
    assert!(acc.is_empty(), "a rectangle with no area damages nothing");
    acc.accumulate(Rect { x: 3, y: 4, width: 5, height: 6 });
    assert!(!acc.is_empty());
    assert_eq!(drained(&mut acc).len(), 1);
    assert!(acc.is_empty(), "drained");
    acc.mark_full(64, 48);
    assert!(!acc.is_empty(), "a full mark");
}

#[test]
fn two_whose_box_costs_exactly_the_slack_fold_into_one() {
    let wide = Rect { x: 0, y: 0, width: 128, height: 64 };
    let under = Rect { x: 64, y: 64, width: 64, height: 64 };
    let boxed = Rect { x: 0, y: 0, width: 128, height: 128 };
    assert_eq!(
        boxed.area(),
        wide.area() + under.area() + SLACK,
        "the box costs the slack, no more"
    );
    let mut acc = DamageAccumulator::new();
    acc.accumulate(wide);
    acc.accumulate(under);
    assert_eq!(drained(&mut acc), [(0, 0, 128, 128)]);
}
