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
//! The ASCII look (city_neon ascii.rs): a dark cell stays empty, a bright
//! The ASCII look's cells kept from frame to frame (city_neon ascii_cells.rs):
//! whatever changes between frames, and however little room there is, each
//! cell's character is the one its pixels set, as if nothing were kept.

use city_neon::ascii_cells::{all, Cells};
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::cap_from_now;
use super::neon::neon_city;
use crate::city::looks::{Look, Looks};

/// A picture of `w` by `h`, the same for the same seed.
fn picture(w: usize, h: usize, seed: u32) -> Vec<u32> {
    (0..(w * h) as u32).map(|i| (i ^ seed).wrapping_mul(0x9E37_79B9) >> 8).collect()
}

/// The next value of a small generator, for where a frame changes.
fn next(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

#[test]
fn a_kept_cell_is_the_cell_its_pixels_set() {
    // Sizes that end mid cell as well as on one.
    for (w, h) in [(960, 540), (37, 19), (4, 8), (5, 9)] {
        let mut cells = Cells::default();
        let mut out = picture(w, h, 1);
        let mut seed = 0x2545_F491;
        for frame in 0..40 {
            assert_eq!(cells.of(&out, (w, h)), all(&out, (w, h)), "{w}x{h} frame {frame}");
            // Most frames change a few pixels, some none, some a band.
            match frame % 5 {
                0 => {}
                1 => {
                    let at = next(&mut seed) as usize % out.len();
                    out[at] ^= 1;
                }
                4 => {
                    let y = next(&mut seed) as usize % h;
                    out[y * w..(y + 1) * w].iter_mut().for_each(|p| *p = next(&mut seed));
                }
                _ => (0..16).for_each(|_| {
                    let at = next(&mut seed) as usize % out.len();
                    out[at] = next(&mut seed) & 0x00FF_FFFF;
                }),
            }
        }
    }
}

#[test]
fn a_new_size_sets_every_cell_again() {
    let mut cells = Cells::default();
    let a = picture(64, 32, 3);
    assert_eq!(cells.of(&a, (64, 32)), all(&a, (64, 32)));
    // The same pixels read as another size are other cells.
    assert_eq!(cells.of(&a, (32, 64)), all(&a, (32, 64)));
    let b = picture(40, 24, 5);
    assert_eq!(cells.of(&b, (40, 24)), all(&b, (40, 24)));
}

#[test]
fn with_no_room_to_keep_them_each_cell_is_set_as_before() {
    let (w, h) = (960, 540);
    let out = picture(w, h, 7);
    let mut cells = Cells::default();
    // Room for the frame's characters, not for the picture they are kept from.
    cap_from_now(Some(w * h));
    let got = cells.of(&out, (w, h));
    cap_from_now(None);
    assert_eq!(got, all(&out, (w, h)));
    assert_eq!(cells.bytes(), 0, "held nothing it could not keep");
    // With room again, it keeps them.
    assert_eq!(cells.of(&out, (w, h)), all(&out, (w, h)));
    assert!(cells.bytes() >= w * h * 4);
    cells.forget();
    assert_eq!(cells.bytes(), 0);
}

/// The cells are kept as the neon picture's own buffers are, through the
/// other looks (heap_4k.rs: a second round asks for no large block).
#[test]
fn the_cells_are_kept_through_the_other_looks() {
    let city = neon_city();
    let (w, h) = (640u32, 360u32);
    let mut px = vec![0u32; (w * h) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let mut looks = Looks::default();
    let mut first = None;
    let order = [Look::Ascii, Look::Neon, Look::Model, Look::Blueprint, Look::Ascii];
    for (f, look) in order.iter().enumerate() {
        looks.before(theme, true, Some(0));
        let at = (city.t_ms, f as u64 * 16);
        assert_eq!(looks.draw(*look, &city, at, (&mut px, w as usize), (w, h)), Ok(()));
        let held = looks.neon.cells.bytes();
        assert!(held > 0, "{} let the ASCII look's cells go", look.name());
        assert_eq!(*first.get_or_insert(held), held, "{}", look.name());
    }
}
