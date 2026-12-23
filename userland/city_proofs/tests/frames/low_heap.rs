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
//! The heap of the City at 4K: each look D steps to, drawn and graded at
//! The City on a short heap (capsule_city city/looks.rs): every look is
//! drawn or gives way to the Blueprint and says so, and nothing it asks for
//! past the heap ends it. The cap is the counting allocator's (counted.rs),
//! which refuses a block past it as a heap that cannot grow does; a block
//! the City could not do without would end the test.

use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::{cap_from_now, from_now, live, peak};
use super::neon::neon_city;
use crate::city::looks::{Look, Looks, NEON_BYTES_PER_PX, NO_ROOM};

const MIB: usize = 1 << 20;
const LOOKS: [Look; 4] = [Look::Ascii, Look::Neon, Look::Model, Look::Blueprint];

/// What `look` drew, frame after frame, at `w` by `h` with the heap capped
/// `cap` past what the test held: the last answer, and whether any pixel
/// was drawn.
fn drawn(look: Look, (w, h): (u32, u32), cap: Option<usize>) -> (Result<(), &'static str>, bool) {
    let city = neon_city();
    let mut px = vec![0u32; (w * h) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let mut looks = Looks::default();
    cap_from_now(cap);
    let mut said = Ok(());
    for f in 0..3 {
        looks.before(theme, true, Some(0));
        said = looks.draw(look, &city, (city.t_ms, f * 16), (&mut px, w as usize), (w, h));
        looks.grade.apply(&CITY_THEMES[theme], (&mut px, w as usize), (w, h), true);
    }
    cap_from_now(None);
    (said, px.iter().any(|&p| p != 0))
}

/* 256 MiB of memory for the whole desktop leaves the City little: with 16
 * MiB the neon looks could not take their buffers, and the City ended in
 * the allocator with its window. Each now gives way to the Blueprint. */
#[test]
fn on_a_short_heap_the_neon_looks_give_way_and_every_look_draws() {
    for size in [(1920, 1080), (3840, 2160)] {
        for look in LOOKS {
            let (said, drew) = drawn(look, size, Some(16 * MIB));
            assert!(drew, "{} at {size:?} drew nothing", look.name());
            match look {
                Look::Ascii | Look::Neon => assert_eq!(said, Err(NO_ROOM), "{}", look.name()),
                _ => assert_eq!(said, Ok(()), "{} at {size:?}", look.name()),
            }
        }
    }
}

#[test]
fn with_room_for_them_the_neon_looks_draw_themselves() {
    for look in LOOKS {
        assert_eq!(drawn(look, (1920, 1080), Some(64 * MIB)).0, Ok(()), "{}", look.name());
    }
}

/// What the probe asks for holds what a neon look takes: a picture of a
/// 1080 screen is 960 by 540, at any size up to 4K. Beside it the grade may
/// keep a trail the size of the window, which it takes only when the heap
/// gives it (grade.rs), and the window's own pixels are the test's.
#[test]
fn the_neon_looks_take_no_more_than_the_probe_asked_for() {
    for look in [Look::Ascii, Look::Neon] {
        for (w, h) in [(1280u32, 800u32), (1920, 1080), (3840, 2160)] {
            let k = (h as usize).div_ceil(540).max(2);
            let asked = (w as usize / k) * (h as usize / k) * NEON_BYTES_PER_PX;
            let base = live();
            from_now();
            let _ = drawn(look, (w, h), None);
            let (window, trail) = ((w * h * 4) as usize, (w * h * 4) as usize);
            let took = (peak() - base) as usize - window - trail;
            assert!(
                took <= asked,
                "{} at {w}x{h} took {took} B, the probe asks {asked}",
                look.name()
            );
        }
    }
}
