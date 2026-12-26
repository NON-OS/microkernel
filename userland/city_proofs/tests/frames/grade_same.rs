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

//! The grade taken a row at a time (capsule_city city/grade.rs rows_whole and
//! rows_halved, its channels in one product and its byte max in grade_ink.rs)
//! is the grade it was, a pixel at a time and a channel at a time: kept here
//! as it stood, it grades the same frames over the same frames, and every
//! pixel and every trail cell comes out the same. Every theme, the trail on
//! and off, a cell to each pixel and a cell to each 2x2 block, odd widths
//! and heights, a stride past the width, a frame cut short in a row.

use nonos_toolkit::design::city_theme::{CityTheme, CITY_THEMES};

use std::sync::atomic::Ordering::Relaxed;
use std::sync::Mutex;

use crate::city::grade::{brighter, persist, scale, Grade, EACH_PIXEL, HALF_AT};

/// One way at a time: the switch to a pixel at a time is the process's.
static ONE: Mutex<()> = Mutex::new(());

/// The grade as it was, whole: one pixel, one channel at a time.
mod was {
    pub fn persist(now: u32, last: u32, persist: u32) -> u32 {
        let ch = |s: u32| {
            let held = ((last >> s) & 0xFF) * persist / 256;
            ((now >> s) & 0xFF).max(held) << s
        };
        ch(16) | ch(8) | ch(0)
    }

    pub fn scale(c: u32, k: u32) -> u32 {
        let ch = |s: u32| ((((c >> s) & 0xFF) * k / 256) & 0xFF) << s;
        ch(16) | ch(8) | ch(0)
    }

    pub fn brighter(a: u32, b: u32) -> u32 {
        let ch = |s: u32| ((a >> s) & 0xFF).max((b >> s) & 0xFF) << s;
        ch(16) | ch(8) | ch(0)
    }

    pub fn trail(
        (last, acc): (&mut [u32], &mut [u32]),
        c: u32,
        k: u32,
        (x, y): (usize, usize),
        (w, h, halved): (usize, usize, bool),
    ) -> u32 {
        let s = halved as usize;
        let i = (y >> s) * ((w + s) >> s) + (x >> s);
        let c = persist(c, last[i], k);
        if s == 0 {
            last[i] = c;
            return c;
        }
        let a = &mut acc[x >> 1];
        *a = if x & 1 == 0 && y & 1 == 0 { c } else { brighter(*a, c) };
        if (y & 1 == 1 || y + 1 == h) && (x & 1 == 1 || x + 1 == w) {
            last[i] = *a;
        }
        c
    }
}

/// The frame loop as it was, over cells kept by the caller.
fn grade_was(
    theme: &CityTheme,
    (px, stride): (&mut [u32], usize),
    (w, h): (usize, usize),
    (last, acc): (&mut [u32], &mut [u32]),
    (trail, half): (bool, bool),
) {
    for y in 0..h {
        let dim = if theme.scanline > 0 && y % 2 == 1 { 256 - theme.scanline } else { 256 };
        let mut seen: Option<(u32, u32)> = None;
        for x in 0..w {
            let Some(p) = px.get_mut(y * stride + x) else { return };
            let mut c = match seen {
                Some((was, ink)) if was == *p => ink,
                _ => theme.ink(*p),
            };
            seen = Some((*p, c));
            if trail {
                c = was::trail((&mut *last, &mut *acc), c, theme.persist, (x, y), (w, h, half));
            }
            if dim != 256 {
                c = was::scale(c, dim);
            }
            *p = (*p >> 24 << 24) | c;
        }
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    /// A frame as a city draws one: runs of one colour, the odd alpha byte.
    fn frame(&mut self, n: usize) -> Vec<u32> {
        let mut out = Vec::with_capacity(n);
        let mut c = 0;
        while out.len() < n {
            if !self.next().is_multiple_of(3) {
                c = self.next();
            }
            let run = 1 + self.next() as usize % 5;
            out.extend(core::iter::repeat_n(c, run.min(n - out.len())));
        }
        out
    }
}

/// `frames` frames of `w` by `h` (rows `stride` apart, `len` pixels handed
/// over) graded both ways, moving as `moving` says frame by frame.
fn same(
    theme: &CityTheme,
    (w, h, stride, len): (usize, usize, usize, usize),
    moving: &[bool],
    r: &mut Rng,
) {
    let half = w * h > HALF_AT;
    let cells = if half { w.div_ceil(2) * h.div_ceil(2) } else { w * h };
    let (mut now, mut last, mut acc) =
        (Grade::default(), vec![0u32; cells], vec![0u32; w.div_ceil(2)]);
    for (f, &mv) in moving.iter().enumerate() {
        let drawn = r.frame(len);
        let (mut got, mut want) = (drawn.clone(), drawn);
        now.apply(theme, (&mut got, stride), (w as u32, h as u32), mv);
        let trail = mv && theme.persist > 0;
        if !trail {
            last.iter_mut().for_each(|c| *c = 0);
        }
        grade_was(theme, (&mut want, stride), (w, h), (&mut last, &mut acc), (trail, half));
        let at = got.iter().zip(&want).position(|(a, b)| a != b);
        assert_eq!(at, None, "{} {w}x{h} stride {stride} len {len} frame {f}", theme.name);
    }
}

#[test]
fn a_row_at_a_time_grades_every_pixel_as_one_at_a_time_did() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    small(Rng(0x4752_4144_4521));
}

#[test]
fn with_no_room_for_a_row_a_pixel_at_a_time_grades_as_it_did() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    EACH_PIXEL.store(true, Relaxed);
    small(Rng(0x4541_4348));
    let mut r = Rng(0x4541_4349);
    same(&CITY_THEMES[2], (2049, 2049, 2051, 2051 * 2049 - 1000), &[true, true], &mut r);
    EACH_PIXEL.store(false, Relaxed);
}

fn small(mut r: Rng) {
    let moving = [true, true, true, false, true, true];
    for theme in &CITY_THEMES {
        for (w, h) in [(1, 1), (2, 2), (3, 3), (7, 5), (64, 33), (1921, 3)] {
            same(theme, (w, h, w, w * h), &moving, &mut r);
            same(theme, (w, h, w + 3, (w + 3) * h), &moving, &mut r);
            // A frame handed over short of its last rows, cut inside a row.
            same(theme, (w, h, w, (w * h).saturating_sub(w / 2 + 1)), &moving, &mut r);
            // Rows nearer than a row's width, so a row cut short is followed
            // by one that starts inside the pixels handed over.
            if w > 2 && h > 2 {
                let cut = (h / 2) * (w - 2) + w - 1;
                same(theme, (w, h, w - 2, cut), &moving, &mut r);
            }
        }
    }
}

#[test]
fn past_4_mp_a_row_at_a_time_grades_the_halved_trail_as_it_was() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = Rng(0x4841_4c46);
    for theme in CITY_THEMES.iter().filter(|t| t.persist > 0) {
        for (w, h) in [(3840, 2160), (2049, 2049)] {
            assert!(w * h > HALF_AT);
            same(theme, (w, h, w, w * h), &[true, true, true], &mut r);
        }
        same(theme, (2049, 2049, 2051, 2051 * 2049 - 1000), &[true, true], &mut r);
    }
}

#[test]
fn every_theme_keeps_its_fades_within_one_product() {
    // The channels of a pixel share one product only while no channel's
    // product outgrows its 16 bits: k at most 256.
    for t in &CITY_THEMES {
        assert!(t.persist <= 256 && t.scanline <= 256, "{}", t.name);
    }
}

#[test]
fn a_channel_sum_in_one_product_is_the_sum_a_channel_at_a_time() {
    let mut r = Rng(0x5357_4152);
    for _ in 0..200_000 {
        let (a, b, k) = (r.next(), r.next(), r.next() % 257);
        assert_eq!(scale(a, k), was::scale(a, k), "scale {a:08x} by {k}");
        assert_eq!(brighter(a, b), was::brighter(a, b), "brighter {a:08x} {b:08x}");
        assert_eq!(persist(a, b, k), was::persist(a, b, k), "persist {a:08x} {b:08x} {k}");
    }
}
