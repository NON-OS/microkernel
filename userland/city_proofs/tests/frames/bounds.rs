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
//! The renderer stays inside its frame: any size down to one pixel draws
//! without a fault, the padding of a row past the width is never written, and a
//! frame too small for its stride is refused rather than drawn.

use city_proofs::{replay, TERMINAL16};
use nonos_city::{render, Frame};

const PAD: u32 = 0x5A5A_5A5A;

#[test]
fn any_frame_size_draws_inside_its_rows() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    for (w, h) in [(1, 1), (2, 3), (37, 19), (333, 77), (64, 480), (1024, 2)] {
        let stride = w as usize + 13;
        let mut px = vec![PAD; stride * h as usize];
        let mut f = Frame::new(&mut px, stride, w, h).unwrap();
        render(&city, city.t_ms, &mut f);
        for row in px.chunks(stride) {
            assert!(row[w as usize..].iter().all(|p| *p == PAD), "{w}x{h} wrote into the padding");
        }
    }
}

#[test]
fn a_frame_that_does_not_fit_its_pixels_is_refused() {
    let mut px = vec![0u32; 100];
    assert!(Frame::new(&mut px, 10, 11, 10).is_none(), "wider than its stride");
    assert!(Frame::new(&mut px, 10, 10, 11).is_none(), "more rows than its pixels");
    assert!(Frame::new(&mut px, 10, 10, 10).is_some());
}
