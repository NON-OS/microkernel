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

//! A path as the brand kit writes it (absolute M, C, L, H, V, Z), flattened
//! to straight edges and filled even-odd with four sub-rows a pixel and the
//! exact share of each pixel a span covers: the mark at any size, crisp, no
//! allocation.

use crate::path_tokens::Tokens;

pub const MAX_EDGES: usize = 1536;
const SEGMENTS: usize = 16;

/// Straight edges in view box units.
pub struct Edges {
    pub(crate) e: [(f32, f32, f32, f32); MAX_EDGES],
    pub(crate) n: usize,
}

impl Edges {
    /// The edges of subpaths `from` up to `to` of `path`.
    pub fn of(path: &str, from: usize, to: usize) -> Edges {
        let mut out = Edges { e: [(0.0, 0.0, 0.0, 0.0); MAX_EDGES], n: 0 };
        let mut t = Tokens { s: path.as_bytes(), i: 0 };
        let (mut sub, mut cur, mut start, mut cmd) = (0usize, (0.0, 0.0), (0.0, 0.0), b'M');
        loop {
            if let Some(c) = t.command() {
                cmd = c;
            } else if t.i >= t.s.len() {
                break;
            }
            let keep = sub > from && sub <= to;
            let line = |a: (f32, f32), b: (f32, f32), out: &mut Edges| {
                if keep && out.n < MAX_EDGES && a.1 != b.1 {
                    out.e[out.n] = (a.0, a.1, b.0, b.1);
                    out.n += 1;
                }
            };
            match cmd {
                b'M' => {
                    sub += 1;
                    cur = (t.number(), t.number());
                    start = cur;
                    cmd = b'L';
                }
                b'L' => {
                    let p = (t.number(), t.number());
                    line(cur, p, &mut out);
                    cur = p;
                }
                b'H' | b'V' => {
                    let v = t.number();
                    let p = if cmd == b'H' { (v, cur.1) } else { (cur.0, v) };
                    line(cur, p, &mut out);
                    cur = p;
                }
                b'C' => {
                    let (a, b, c) = (
                        (t.number(), t.number()),
                        (t.number(), t.number()),
                        (t.number(), t.number()),
                    );
                    let mut prev = cur;
                    for k in 1..=SEGMENTS {
                        let s = k as f32 / SEGMENTS as f32;
                        let r = 1.0 - s;
                        let x = r * r * r * cur.0
                            + 3.0 * r * r * s * a.0
                            + 3.0 * r * s * s * b.0
                            + s * s * s * c.0;
                        let y = r * r * r * cur.1
                            + 3.0 * r * r * s * a.1
                            + 3.0 * r * s * s * b.1
                            + s * s * s * c.1;
                        line(prev, (x, y), &mut out);
                        prev = (x, y);
                    }
                    cur = c;
                }
                b'Z' | b'z' => {
                    line(cur, start, &mut out);
                    cur = start;
                }
                _ => break,
            }
        }
        out
    }
}
