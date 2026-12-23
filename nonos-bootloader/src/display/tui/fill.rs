// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Filling an outline with exact edges: every line adds the signed area it
//! covers to the pixels it crosses, and a running sum along each row turns
//! that into coverage. The nonzero rule holds as long as holes turn against
//! what they are cut from, which assets/fonts/make_outlines.py sees to.

use super::canvas::{blend, Canvas, Paint};

/// A point in display pixels.
pub type Point = (f32, f32);

/// The shape being filled: its pixel box, clipped to the band by rows.
pub struct Fill<'c, 'a> {
    c: &'c mut Canvas<'a>,
    x0: i32,
    y0: i32,
    w: usize,
    h: usize,
}

fn floor(v: f32) -> i32 {
    let i = v as i32;
    if (i as f32) > v {
        i - 1
    } else {
        i
    }
}

impl<'c, 'a> Fill<'c, 'a> {
    /// A shape inside the box from `lo` to `hi`; None when no row of it is in
    /// the band or it is larger than any display.
    pub fn new(c: &'c mut Canvas<'a>, lo: Point, hi: Point) -> Option<Fill<'c, 'a>> {
        let (x0, x1) = (floor(lo.0), floor(hi.0) + 1);
        let y0 = floor(lo.1).max(c.y0);
        let y1 = (floor(hi.1) + 1).min(c.y0 + c.h);
        if y0 >= y1 || x0 >= x1 || x1 - x0 > 16_384 {
            return None;
        }
        let (w, h) = ((x1 - x0) as usize + 2, (y1 - y0) as usize);
        c.cover.clear();
        c.cover.try_reserve(w * h).ok()?;
        c.cover.resize(w * h, 0.0);
        Some(Fill { c, x0, y0, w, h })
    }

    fn add(&mut self, row: usize, x: usize, v: f32) {
        if let Some(a) = self.c.cover.get_mut(row * self.w + x.min(self.w - 1)) {
            *a += v;
        }
    }

    /// Rows are taken in display coordinates, so a shape that spans two bands
    /// is the same to the last bit as one filled whole.
    pub fn line(&mut self, a: Point, b: Point) {
        let (dir, a, b) = if a.1 < b.1 { (1.0, a, b) } else { (-1.0, b, a) };
        let left = a.0 - self.x0 as f32;
        let (first, end) = (self.y0 as f32, (self.y0 + self.h as i32) as f32);
        if b.1 <= first || a.1 >= end || a.1 == b.1 {
            return;
        }
        let slope = (b.0 - a.0) / (b.1 - a.1);
        let x = |y: f32| (left + (y - a.1) * slope).max(0.0);
        let mut row = floor(a.1.max(first));
        while (row as f32) < b.1.min(end) {
            let (top, foot) = ((row as f32).max(a.1), (row as f32 + 1.0).min(b.1));
            let (p, q) = (x(top), x(foot));
            self.span((row - self.y0) as usize, p.min(q), p.max(q), (foot - top) * dir);
            row += 1;
        }
    }

    /// An edge crossing row `row` from `x0` to `x1`, `d` of a row tall.
    fn span(&mut self, row: usize, x0: f32, x1: f32, d: f32) {
        let (i0, i1) = (x0 as usize, x1 as usize);
        if i0 == i1 {
            let right = (x0 + x1) * 0.5 - i0 as f32;
            self.add(row, i0, d * (1.0 - right));
            self.add(row, i0 + 1, d * right);
            return;
        }
        /* Per pixel crossed: the height the edge takes there, and how much of
         * that pixel lies left of it. */
        let per = d / (x1 - x0);
        for i in i0..=i1 {
            let (l, r) = (x0.max(i as f32), x1.min(i as f32 + 1.0));
            let (dy, right) = (per * (r - l), (l + r) * 0.5 - i as f32);
            self.add(row, i, dy * (1.0 - right));
            self.add(row, i + 1, dy * right);
        }
    }

    /// A quadratic curve in `n` lines.
    pub fn curve(&mut self, a: Point, ctrl: Point, b: Point, n: u32) {
        let mut from = a;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            let to = (p * a.0 + q * ctrl.0 + r * b.0, p * a.1 + q * ctrl.1 + r * b.1);
            self.line(from, to);
            from = to;
        }
    }

    /// Paint the shape, each pixel weighed by `part` of its centre.
    pub fn finish(self, p: Paint, part: impl Fn(Point) -> f32) {
        let cover = core::mem::take(&mut self.c.cover);
        for (row, line) in cover.chunks(self.w).enumerate() {
            let (y, mut sum) = (self.y0 + row as i32, 0.0f32);
            for (i, v) in line.iter().enumerate() {
                sum += v;
                let x = self.x0 + i as i32;
                let mut a = sum.abs().min(1.0) * p.a as f32;
                if a >= 0.5 {
                    a *= part((x as f32 + 0.5, y as f32 + 0.5));
                    for px in self.c.row(x, x + 1, y) {
                        *px = blend(*px, p.rgb, (a + 0.5) as u32);
                    }
                }
            }
        }
        self.c.cover = cover;
    }
}

/// Fill a polygon.
pub fn polygon(c: &mut Canvas<'_>, points: &[Point], p: Paint) {
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for q in points {
        lo = (lo.0.min(q.0), lo.1.min(q.1));
        hi = (hi.0.max(q.0), hi.1.max(q.1));
    }
    let Some(&last) = points.last() else { return };
    let Some(mut f) = Fill::new(c, lo, hi) else { return };
    let mut from = last;
    for &to in points {
        f.line(from, to);
        from = to;
    }
    f.finish(p, |_| 1.0);
}
