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

//! The art behind the boot screens, in the NXA format that
//! assets/art/make_art.py writes: YCbCr with half-size chroma, 8 by 8 DCT
//! blocks, coefficients as Exp-Golomb runs and levels.
//!
//! The decoder trusts nothing in the bytes: every count, run, level and
//! offset is bounded, a header asks for no more memory than its body can
//! fill, and a damaged image gives None, never a partial picture or a
//! panic. The art sits inside the signed loader, and a screen with no art
//! still boots, on plain ink.
//!
//! "NXA1", u16le width, u16le height, 64 luma and 64 chroma quantisers in
//! zigzag order, u32le body length, body. The body holds every 16 by 16
//! macroblock in raster order: four luma blocks, then Cb, then Cr. A block is
//! its DC as a signed code against the previous block of its plane, the
//! count of nonzero AC coefficients, and per coefficient the zeros before it
//! and its level.

use alloc::vec::Vec;

/// The largest side accepted: an 8K mode.
pub const MAX_W: usize = 7680;
pub const MAX_H: usize = 4320;

const ZZ: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// The largest level and dequantised coefficient. A sample of 8 bits gives at
/// most 1024, and at this bound no sum of the inverse DCT leaves 32 bits.
const COEF: i32 = 4095;
/// The fewest bits a macroblock takes: six blocks of a DC and a count.
const MB_BITS: usize = 12;

/// The DCT basis, s(k) cos((2n+1)k pi/16), in 1/4096.
const COS: [[i32; 8]; 8] = {
    /* 2048 cos(f pi/16) for f = 0..8 */
    let t: [i32; 9] = [2048, 2009, 1892, 1703, 1448, 1138, 784, 400, 0];
    let mut m = [[0i32; 8]; 8];
    let mut k = 0;
    while k < 8 {
        let mut n = 0;
        while n < 8 {
            let a = ((2 * n + 1) * k) % 32;
            let (f, neg) = match a {
                0..=8 => (a, false),
                9..=16 => (16 - a, true),
                17..=24 => (a - 16, true),
                _ => (32 - a, false),
            };
            let v = if k == 0 { 1448 } else { t[f] };
            m[k][n] = if neg { -v } else { v };
            n += 1;
        }
        k += 1;
    }
    m
};

/// A decoded picture, 0xFFRRGGBB a pixel, row by row.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Art {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

struct Bits<'a> {
    b: &'a [u8],
    at: usize,
}

impl Bits<'_> {
    /// Every byte was read: what is left is the padding of the last one.
    fn spent(&self) -> bool {
        self.at.div_ceil(8) == self.b.len()
    }

    fn bit(&mut self) -> Option<u32> {
        let byte = *self.b.get(self.at / 8)?;
        let v = (byte >> (7 - self.at % 8)) & 1;
        self.at += 1;
        Some(v as u32)
    }

    /// An unsigned Exp-Golomb code of at most 24 bits of value.
    fn ue(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while self.bit()? == 0 {
            zeros += 1;
            if zeros > 24 {
                return None;
            }
        }
        let mut v = 1u32;
        for _ in 0..zeros {
            v = v << 1 | self.bit()?;
        }
        Some(v - 1)
    }

    fn se(&mut self) -> Option<i32> {
        let u = self.ue()? as i32;
        Some(if u & 1 == 1 { (u + 1) / 2 } else { -(u / 2) })
    }
}

struct Head<'a> {
    w: usize,
    h: usize,
    ql: [i32; 64],
    qc: [i32; 64],
    body: &'a [u8],
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]) as usize)
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    let s = b.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
}

fn head(b: &[u8]) -> Option<Head<'_>> {
    if b.get(..4)? != b"NXA1" {
        return None;
    }
    let (w, h) = (u16_at(b, 4)?, u16_at(b, 6)?);
    if w == 0 || h == 0 || w > MAX_W || h > MAX_H {
        return None;
    }
    let mut ql = [0i32; 64];
    let mut qc = [0i32; 64];
    for i in 0..64 {
        ql[i] = *b.get(8 + i)? as i32;
        qc[i] = *b.get(72 + i)? as i32;
    }
    if ql.contains(&0) || qc.contains(&0) {
        return None;
    }
    let len = u32_at(b, 136)?;
    let body = b.get(140..140usize.checked_add(len)?)?;
    if 140 + len != b.len() {
        return None;
    }
    Some(Head { w, h, ql, qc, body })
}

/// One block: its DC against `pred`, then its AC runs and levels, into
/// natural order, dequantised.
fn block(bits: &mut Bits, q: &[i32; 64], pred: &mut i32, out: &mut [i32; 64]) -> Option<()> {
    *out = [0; 64];
    let dc = pred.checked_add(bits.se()?)?;
    if dc.abs() > COEF {
        return None;
    }
    *pred = dc;
    out[0] = (dc * q[0]).clamp(-COEF, COEF);
    let n = bits.ue()? as usize;
    if n > 63 {
        return None;
    }
    let mut pos = 1usize;
    for _ in 0..n {
        pos = pos.checked_add(bits.ue()? as usize)?;
        if pos > 63 {
            return None;
        }
        let level = bits.se()?;
        if level.abs() > COEF {
            return None;
        }
        out[ZZ[pos] as usize] = (level * q[pos]).clamp(-COEF, COEF);
        pos += 1;
    }
    Some(())
}

/// The inverse DCT of `c` into 8 by 8 samples around 128, clamped.
fn idct(c: &[i32; 64], out: &mut [u8; 64]) {
    if c[1..].iter().all(|&v| v == 0) {
        let v = (128 + (c[0] + 4 * c[0].signum()) / 8).clamp(0, 255) as u8;
        *out = [v; 64];
        return;
    }
    let mut t = [0i32; 64];
    for r in 0..8 {
        for n in 0..8 {
            let s: i32 = (0..8).map(|k| COS[k][n] * c[r * 8 + k]).sum();
            t[r * 8 + n] = (s + 2048) >> 12;
        }
    }
    for col in 0..8 {
        for n in 0..8 {
            let s: i32 = (0..8).map(|k| COS[k][n] * t[k * 8 + col]).sum();
            out[n * 8 + col] = (128 + ((s + 2048) >> 12)).clamp(0, 255) as u8;
        }
    }
}

fn rgb(y: u8, cb: u8, cr: u8) -> u32 {
    let (y, cb, cr) = (y as i32 * 1024, cb as i32 - 128, cr as i32 - 128);
    let r = (y + 1436 * cr + 512) >> 10;
    let g = (y - 352 * cb - 731 * cr + 512) >> 10;
    let b = (y + 1815 * cb + 512) >> 10;
    0xFF00_0000
        | (r.clamp(0, 255) as u32) << 16
        | (g.clamp(0, 255) as u32) << 8
        | b.clamp(0, 255) as u32
}

/// Decode the next macroblock into its place in `px`, at (`x0`, `y0`).
fn macroblock(
    bits: &mut Bits,
    h: &Head,
    pred: &mut [i32; 3],
    (x0, y0): (usize, usize),
    px: &mut [u32],
) -> Option<()> {
    let mut c = [0i32; 64];
    let mut s = [[0u8; 64]; 6];
    for (i, out) in s.iter_mut().enumerate() {
        let (q, plane) = if i < 4 { (&h.ql, 0) } else { (&h.qc, i - 3) };
        block(bits, q, &mut pred[plane], &mut c)?;
        idct(&c, out);
    }
    for dy in 0..16.min(h.h - y0) {
        let row = px.get_mut((y0 + dy) * h.w + x0..)?;
        for (dx, p) in row.iter_mut().enumerate().take(16.min(h.w - x0)) {
            let l = s[(dy / 8) * 2 + dx / 8][(dy % 8) * 8 + dx % 8];
            let ci = (dy / 2) * 8 + dx / 2;
            *p = rgb(l, s[4][ci], s[5][ci]);
        }
    }
    Some(())
}

/// Decode an image; None when any part of it is damaged.
pub fn decode(b: &[u8]) -> Option<Art> {
    let h = head(b)?;
    if h.body.len() * 8 < h.w.div_ceil(16) * h.h.div_ceil(16) * MB_BITS {
        return None;
    }
    let mut px = Vec::new();
    px.try_reserve_exact(h.w * h.h).ok()?;
    px.resize(h.w * h.h, 0);
    let mut bits = Bits { b: h.body, at: 0 };
    let mut pred = [0i32; 3];
    for y0 in (0..h.h).step_by(16) {
        for x0 in (0..h.w).step_by(16) {
            macroblock(&mut bits, &h, &mut pred, (x0, y0), &mut px)?;
        }
    }
    bits.spent().then_some(Art { w: h.w, h: h.h, px })
}
