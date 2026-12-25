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

//! A TrueType file assembled in the test, the smallest a parser takes: head,
//! hhea, maxp, cmap (format 12), hmtx, loca (long) and glyf, so each hostile
//! case can change one field or one table and nothing else.

pub type Tables = Vec<([u8; 4], Vec<u8>)>;

fn be16(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_be_bytes());
}

fn be32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_be_bytes());
}

/* The offset table and directory, then each table at a 4-byte boundary. The
 * checksums are left zero: a reader may not trust them, so none of these
 * cases leans on them. */
pub fn assemble(tables: &Tables) -> Vec<u8> {
    let mut t = tables.clone();
    t.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Vec::new();
    be32(&mut out, 0x0001_0000);
    be16(&mut out, t.len() as u16);
    out.extend_from_slice(&[0; 6]);
    let mut at = 12 + 16 * t.len();
    for (tag, data) in &t {
        out.extend_from_slice(tag);
        be32(&mut out, 0);
        be32(&mut out, at as u32);
        be32(&mut out, data.len() as u32);
        at += data.len().div_ceil(4) * 4;
    }
    for (_, data) in &t {
        out.extend_from_slice(data);
        out.resize(out.len().div_ceil(4) * 4, 0);
    }
    out
}

pub fn head(upem: u16) -> Vec<u8> {
    let mut v = Vec::new();
    be32(&mut v, 0x0001_0000);
    be32(&mut v, 0x0001_0000);
    be32(&mut v, 0);
    be32(&mut v, 0x5F0F_3CF5);
    be16(&mut v, 0);
    be16(&mut v, upem);
    v.extend_from_slice(&[0; 16]);
    [0u16, 0, 1000, 1000].iter().for_each(|&b| be16(&mut v, b));
    [0u16, 8, 2, 1, 0].iter().for_each(|&b| be16(&mut v, b));
    v
}

pub fn hhea(metrics: u16) -> Vec<u8> {
    let mut v = Vec::new();
    be32(&mut v, 0x0001_0000);
    [800u16, (-200i16) as u16, 0, 1000, 0, 0, 1000, 1, 0, 0, 0, 0, 0, 0, 0]
        .iter()
        .for_each(|&b| be16(&mut v, b));
    be16(&mut v, metrics);
    v
}

pub fn maxp(glyphs: u16) -> Vec<u8> {
    let mut v = Vec::new();
    be32(&mut v, 0x0000_5000);
    be16(&mut v, glyphs);
    v
}

/* A (3, 10) cmap of format 12: each group maps start..=end to glyphs from
 * `first` on. */
pub fn cmap(groups: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut v = Vec::new();
    [0u16, 1, 3, 10].iter().for_each(|&b| be16(&mut v, b));
    be32(&mut v, 12);
    be16(&mut v, 12);
    be16(&mut v, 0);
    be32(&mut v, 16 + 12 * groups.len() as u32);
    be32(&mut v, 0);
    be32(&mut v, groups.len() as u32);
    for &(s, e, g) in groups {
        [s, e, g].iter().for_each(|&x| be32(&mut v, x));
    }
    v
}

pub fn hmtx(n: u16) -> Vec<u8> {
    let mut v = Vec::new();
    (0..n).for_each(|_| {
        be16(&mut v, 600);
        be16(&mut v, 0);
    });
    v
}

/* A simple glyph: one closed four-point contour, the box x0,y0 to x1,y1. */
pub fn square(x0: i16, y0: i16, x1: i16, y1: i16) -> Vec<u8> {
    let mut v = Vec::new();
    [1i16, x0, y0, x1, y1, 3, 0].iter().for_each(|&b| be16(&mut v, b as u16));
    v.extend_from_slice(&[1; 4]);
    let (dx, dy) = (x1.wrapping_sub(x0), y1.wrapping_sub(y0));
    [x0, dx, 0, dx.wrapping_neg()].iter().for_each(|&b| be16(&mut v, b as u16));
    [y0, 0, dy, 0].iter().for_each(|&b| be16(&mut v, b as u16));
    v
}

/* A composite glyph placing each of `refs` at the origin. */
pub fn composite(refs: &[u16]) -> Vec<u8> {
    let mut v = Vec::new();
    [-1i16, 0, 0, 500, 500].iter().for_each(|&b| be16(&mut v, b as u16));
    for (i, &g) in refs.iter().enumerate() {
        let more = if i + 1 < refs.len() { 0x20 } else { 0 };
        be16(&mut v, 0x0003 | more);
        be16(&mut v, g);
        be32(&mut v, 0);
    }
    v
}

/* glyf and its long loca. */
pub fn glyf_loca(glyphs: &[Vec<u8>]) -> (Vec<u8>, Vec<u8>) {
    let (mut glyf, mut loca) = (Vec::new(), Vec::new());
    for g in glyphs {
        be32(&mut loca, glyf.len() as u32);
        glyf.extend_from_slice(g);
        glyf.resize(glyf.len().div_ceil(4) * 4, 0);
    }
    be32(&mut loca, glyf.len() as u32);
    (glyf, loca)
}

/* Every table of a face whose glyphs are `glyphs`, A on glyph 1 onwards. */
pub fn face(glyphs: &[Vec<u8>], upem: u16) -> Tables {
    let n = glyphs.len() as u16;
    let (glyf, loca) = glyf_loca(glyphs);
    let groups = [(0x41, 0x40 + n as u32 - 1, 1)];
    std::vec![
        (*b"head", head(upem)),
        (*b"hhea", hhea(n)),
        (*b"maxp", maxp(n)),
        (*b"cmap", cmap(&groups)),
        (*b"hmtx", hmtx(n)),
        (*b"loca", loca),
        (*b"glyf", glyf),
    ]
}

/* The well-formed face the hostile ones start from: an empty glyph 0 and
 * two squares, A and B. */
pub fn base() -> Tables {
    face(&[Vec::new(), square(50, 0, 450, 700), square(100, 100, 400, 400)], 1000)
}

pub fn set(t: &mut Tables, tag: &[u8; 4], data: Vec<u8>) {
    if let Some(e) = t.iter_mut().find(|e| &e.0 == tag) {
        e.1 = data;
    }
}

/* Overwrite the 32-bit big-endian word at `at` in an assembled file. */
pub fn poke32(d: &mut [u8], at: usize, x: u32) {
    d[at..at + 4].copy_from_slice(&x.to_be_bytes());
}

/* Where the directory entry for `tag` sits in an assembled file. */
pub fn entry(d: &[u8], tag: &[u8; 4]) -> usize {
    let n = u16::from_be_bytes([d[4], d[5]]) as usize;
    (0..n).map(|i| 12 + 16 * i).find(|&e| &d[e..e + 4] == tag).expect("table in directory")
}
