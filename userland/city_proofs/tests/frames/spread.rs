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
//! The spread the City says of each 60 paints ([CITY-FRAMES], capsule_city
//! city/frame_spread.rs): the nearest-rank median and 99th percentile and the
//! slowest, so D2 is read per frame and one slow frame is not averaged away.

#[path = "../../../capsule_city/src/city/frame_spread.rs"]
mod frame_spread;

use frame_spread::spread;

#[test]
fn the_spread_is_by_nearest_rank_and_names_the_slowest() {
    assert_eq!(spread(&mut []), None);
    assert_eq!(spread(&mut [7]), Some((7, 7, 7)));
    let mut sixty: Vec<u32> = (1..=60).rev().collect();
    assert_eq!(spread(&mut sixty), Some((30, 60, 60)));
    // 59 frames at 16 ms and one at 400: the median holds, the tail shows it.
    let mut one_slow = vec![16u32; 59];
    one_slow.push(400);
    assert_eq!(spread(&mut one_slow), Some((16, 400, 400)));
    let mut two_slow = vec![16u32; 98];
    two_slow.extend([90, 120]);
    assert_eq!(spread(&mut two_slow), Some((16, 90, 120)));
}
