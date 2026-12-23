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

//! The type of the art screens: outlines of Geist, JetBrains Mono and the
//! official logo from assets/fonts/screens.nxo (make_outlines.py has the
//! format), filled at the size asked for. Every read is bounds-checked, and a
//! character the file lacks takes no room and draws nothing.

use super::canvas::{Canvas, Paint};
use super::fill::{Fill, Point};

static FILE: &[u8] = include_bytes!("../../../assets/fonts/screens.nxo");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Geist 410: sentences and what a key does.
    Text = 0,
    /// Geist 480: entries and options.
    Entry = 1,
    /// Geist 560: titles, labels and keys.
    Strong = 2,
    /// Geist 605: what is selected.
    Select = 3,
    /// JetBrains Mono: hashes, counts and times.
    Mono = 4,
    /// The official logo, 500 units high: a glyph a path, and its mark.
    Logo = 5,
}

/// The paths of the logo, drawn one over the other.
pub const LOGO: &[u8] = b"ABCDEFGH";
/// The mark of the logo, without its tile.
pub const MARK: u8 = 0xD8;

/// A face at a size, in 1/64 px, with `track` thousandths of an em between
/// its characters.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Type {
    pub face: Face,
    pub size64: i32,
    pub track: i32,
}

fn u16_at(at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*FILE.get(at)?, *FILE.get(at + 1)?]))
}

fn i16_at(at: usize) -> Option<i32> {
    u16_at(at).map(|v| v as i16 as i32)
}

fn u32_at(at: usize) -> Option<usize> {
    Some(u16_at(at)? as usize | (u16_at(at + 2)? as usize) << 16)
}

struct Head {
    upem: i32,
    ascent: i32,
    descent: i32,
    count: usize,
    table: usize,
    kern: usize,
}

fn head(face: Face) -> Option<Head> {
    if FILE.get(..4)? != b"NXO1" || face as usize >= *FILE.get(4)? as usize {
        return None;
    }
    let at = 8 + 16 * face as usize;
    Some(Head {
        upem: (u16_at(at)? as i32).max(1),
        ascent: i16_at(at + 2)?,
        descent: i16_at(at + 4)?,
        count: u16_at(at + 6)? as usize,
        table: u32_at(at + 8)?,
        kern: u32_at(at + 12)?,
    })
}

struct Glyph {
    contours: usize,
    advance: i32,
    data: usize,
}

fn glyph(h: &Head, code: u8) -> Option<Glyph> {
    let at = (0..h.count).map(|i| h.table + 8 * i).find(|&at| FILE.get(at) == Some(&code))?;
    Some(Glyph {
        contours: *FILE.get(at + 1)? as usize,
        advance: u16_at(at + 2)? as i32,
        data: u32_at(at + 4)?,
    })
}

/// The adjustment between `a` and `b` in font units; the pairs are sorted.
fn kern(h: &Head, a: u8, b: u8) -> i32 {
    if h.kern == 0 {
        return 0;
    }
    let (mut lo, mut hi) = (0, u16_at(h.kern).unwrap_or(0) as usize);
    while lo < hi {
        let mid = (lo + hi) / 2;
        let at = h.kern + 2 + 4 * mid;
        let (Some(&l), Some(&r)) = (FILE.get(at), FILE.get(at + 1)) else { return 0 };
        match (l, r).cmp(&(a, b)) {
            core::cmp::Ordering::Equal => return i16_at(at + 2).unwrap_or(0),
            core::cmp::Ordering::Less => lo = mid + 1,
            core::cmp::Ordering::Greater => hi = mid,
        }
    }
    0
}

impl Type {
    /// Call `each` with the pen, in 1/64 px, at every character; returns the
    /// pen after the last.
    fn walk(&self, h: &Head, s: &[u8], mut each: impl FnMut(i32, &Glyph)) -> i32 {
        let mut pen = 0i64;
        let track = self.size64 as i64 * self.track as i64 / 1000;
        for (i, &c) in s.iter().enumerate() {
            let Some(g) = glyph(h, c) else { continue };
            each(pen as i32, &g);
            let k = s.get(i + 1).map_or(0, |&n| kern(h, c, n));
            pen += (g.advance + k) as i64 * self.size64 as i64 / h.upem as i64 + track;
        }
        pen as i32
    }

    /// The width of `s` in whole pixels, rounded up.
    pub fn width(&self, s: &[u8]) -> i32 {
        head(self.face).map_or(0, |h| (self.walk(&h, s, |_, _| {}) + 63) >> 6)
    }

    /// The baseline of a line `line` px high with its top at `top`, the
    /// ascent and descent centred in it.
    pub fn baseline(&self, top: i32, line: i32) -> i32 {
        let Some(h) = head(self.face) else { return top };
        let high64 = (h.ascent - h.descent) * self.size64 / h.upem;
        let up64 = h.ascent * self.size64 / h.upem;
        (top * 64 + (line * 64 - high64) / 2 + up64 + 32) >> 6
    }

    /// Draw `s` from `x` on `baseline`; returns its width in pixels.
    pub fn draw(&self, c: &mut Canvas<'_>, x: i32, baseline: i32, s: &[u8], p: Paint) -> i32 {
        let Some(h) = head(self.face) else { return 0 };
        let scale = self.size64 as f32 / 64.0 / h.upem as f32;
        let up = h.ascent * self.size64 / h.upem / 64;
        let down = -h.descent * self.size64 / h.upem / 64;
        let outside = baseline + down + 2 < c.y0 || baseline - up - 2 > c.y0 + c.h;
        let end = self.walk(&h, s, |pen, g| {
            if !outside {
                let at = (x as f32 + pen as f32 / 64.0, baseline as f32);
                outline(c, g, at, scale, p, |_| 1.0);
            }
        });
        #[cfg(test)]
        if self.face != Face::Logo {
            c.texts.push(super::canvas::Said {
                at: (x, baseline - up, x + ((end + 63) >> 6), baseline + down),
                px: self.size64 >> 6,
                paint: p,
                text: s.to_vec(),
            });
        }
        (end + 63) >> 6
    }

    /// The bytes of `s` that fit in `w` px, broken at a space where there is
    /// one, and where the next line starts.
    fn fit(&self, s: &[u8], w: i32) -> (usize, usize) {
        if self.width(s) <= w {
            return (s.len(), s.len());
        }
        let spaces = s.iter().enumerate().filter(|(i, &b)| b == b' ' && *i > 0);
        let cut = spaces.map(|(i, _)| i).take_while(|&i| self.width(&s[..i]) <= w).last();
        if let Some(i) = cut {
            return (i, i + 1);
        }
        let n = (1..s.len()).rev().find(|&n| self.width(&s[..n]) <= w).unwrap_or(1);
        (n, n)
    }

    /// `s` in lines of at most `w` px, each given to `each` with its number.
    /// Returns how many there are.
    pub fn lines(&self, s: &[u8], w: i32, mut each: impl FnMut(i32, &[u8])) -> i32 {
        let (mut rest, mut n) = (s, 0);
        while !rest.is_empty() {
            let (end, next) = self.fit(rest, w);
            each(n, &rest[..end]);
            rest = &rest[next..];
            n += 1;
        }
        n
    }
}

/// Fill the mark of the logo with the top left of its tile at `at` and the
/// tile `high` px high, each pixel weighed by `part` of its centre.
pub fn mark(c: &mut Canvas<'_>, at: Point, high: f32, p: Paint, part: impl Fn(Point) -> f32) {
    let Some(h) = head(Face::Logo) else { return };
    let Some(g) = glyph(&h, MARK) else { return };
    outline(c, &g, (at.0, at.1 + high), high / h.upem as f32, p, part);
}

/// Point `i` of a contour, and whether it is on the curve.
fn point(data: usize, i: usize, at: Point, scale: f32) -> Option<(Point, bool)> {
    let (x, y) = (i16_at(data + 4 * i)?, i16_at(data + 4 * i + 2)?);
    Some(((at.0 + (x >> 1) as f32 * scale, at.1 - y as f32 * scale), x & 1 == 1))
}

fn outline(
    c: &mut Canvas<'_>,
    g: &Glyph,
    at: Point,
    scale: f32,
    p: Paint,
    part: impl Fn(Point) -> f32,
) {
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    let mut data = g.data;
    for _ in 0..g.contours {
        let Some(&n) = FILE.get(data) else { return };
        for i in 0..n as usize {
            let Some((q, _)) = point(data + 1, i, at, scale) else { return };
            lo = (lo.0.min(q.0), lo.1.min(q.1));
            hi = (hi.0.max(q.0), hi.1.max(q.1));
        }
        data += 1 + 4 * n as usize;
    }
    if g.contours == 0 {
        return;
    }
    let steps = 3 + ((hi.1 - lo.1) as u32 / 16).min(12);
    let Some(mut f) = Fill::new(c, lo, hi) else { return };
    let mut data = g.data;
    for _ in 0..g.contours {
        let n = FILE.get(data).copied().unwrap_or(0) as usize;
        contour(&mut f, n, steps, |i| point(data + 1, i, at, scale));
        data += 1 + 4 * n;
    }
    f.finish(p, part);
}

fn mid(a: Point, b: Point) -> Point {
    ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)
}

/// One closed contour of `n` points. Two points in a row off the curve have
/// one on it halfway between them.
fn contour(
    f: &mut Fill<'_, '_>,
    n: usize,
    steps: u32,
    get: impl Fn(usize) -> Option<(Point, bool)>,
) {
    if n < 2 {
        return;
    }
    let (Some((first, on)), Some((last, last_on))) = (get(0), get(n - 1)) else { return };
    let start = match (on, last_on) {
        (true, _) => first,
        (false, true) => last,
        (false, false) => mid(first, last),
    };
    let (mut from, mut ctrl) = (start, None);
    for i in usize::from(on)..n {
        let Some((q, on)) = get(i) else { return };
        match (ctrl, on) {
            (None, true) => {
                f.line(from, q);
                from = q;
            }
            (None, false) => ctrl = Some(q),
            (Some(k), true) => {
                f.curve(from, k, q, steps);
                (from, ctrl) = (q, None);
            }
            (Some(k), false) => {
                let m = mid(k, q);
                f.curve(from, k, m, steps);
                (from, ctrl) = (m, Some(q));
            }
        }
    }
    match ctrl {
        Some(k) => f.curve(from, k, start, steps),
        None => f.line(from, start),
    }
}
