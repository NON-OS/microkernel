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

//! Bands painted on several threads, all joined before the frame is shown,
//! put down the same pixels as the compositor's own frame on one: a whole
//! desk of ten windows, and each frame of a drag, on 1 to 8 threads.

use crate::bench::clock::Clock;
use crate::bench::five::{desk_of, step_of, Kind};
use crate::bench::many::compose_on;
use crate::damage::Rect;

const W: u32 = 900;
const H: u32 = 700;

#[test]
fn bands_painted_on_many_threads_match_one_frame() {
    let clock = Clock::new();
    for threads in [1, 2, 3, 8] {
        let (mut one, mut many) = (desk_of(W, H, 10), desk_of(W, H, 10));
        let _ = one.frame(&clock);
        let whole = Rect { x: 0, y: 0, width: W, height: H };
        while many.damage.drain().is_some() {}
        compose_on(&mut many, whole, threads);
        assert!(one.canvas == many.canvas, "the whole desk on {threads} threads");
        for i in 0..12 {
            step_of(&mut one, Kind::DragFront, i, 10);
            step_of(&mut many, Kind::DragFront, i, 10);
            let _ = one.frame(&clock);
            while let Some(r) = many.damage.drain() {
                compose_on(&mut many, r, threads);
            }
            assert!(one.canvas == many.canvas, "drag step {i} on {threads} threads");
        }
    }
}
