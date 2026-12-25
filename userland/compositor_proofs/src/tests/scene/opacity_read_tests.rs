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

//! The read of a surface for opacity, which joins a row's alpha a run of
//! pixels at a time: one translucent pixel anywhere, in a whole run or in
//! the short run at the end of a row, makes the surface translucent, at
//! every width around the run's length.

use crate::frame_pacer::compose::every_alpha_255;
use crate::sw_blitter::Surface;

fn surface(px: &mut [u32], w: u32, h: u32) -> Surface {
    let byte_len = px.len() as u64 * 4;
    Surface { base_va: px.as_mut_ptr() as u64, stride: w * 4, width: w, height: h, byte_len }
}

#[test]
fn one_translucent_pixel_anywhere_is_found() {
    for w in [1u32, 31, 32, 33, 63, 64, 65, 100] {
        let h = 3;
        let mut px = vec![0xFF20_3040u32; (w * h) as usize];
        assert!(every_alpha_255(&surface(&mut px, w, h), w, h), "{w} wide, all opaque");
        for at in 0..px.len() {
            let mut one = px.clone();
            one[at] = 0xFE20_3040;
            assert!(!every_alpha_255(&surface(&mut one, w, h), w, h), "{w} wide, pixel {at}");
        }
    }
}
