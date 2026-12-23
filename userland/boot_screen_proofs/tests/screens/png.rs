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

//! A picture as PNG, written when BOOT_SHOTS names a directory, and read
//! back for the goldens.

use std::io::Write;

use boot_screen_proofs::screen::Shot;

fn crc(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let c = crc(&out[start..]);
    out.extend_from_slice(&c.to_be_bytes());
}

/// zlib of `raw`: the DEFLATE stream and its Adler-32.
fn zlib(raw: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    z.extend(crate::deflate::deflate(raw));
    let (mut a, mut s) = (1u32, 0u32);
    for &x in raw {
        a = (a + u32::from(x)) % 65_521;
        s = (s + a) % 65_521;
    }
    z.extend_from_slice(&((s << 16) | a).to_be_bytes());
    z
}

/// `shot` as PNG bytes: 8 bit RGB, every row unfiltered.
pub fn encode(shot: &Shot) -> Vec<u8> {
    let mut raw = Vec::with_capacity(shot.px.len() * 3 + shot.h as usize);
    for row in shot.px.chunks(shot.w as usize) {
        raw.push(0);
        row.iter().for_each(|p| raw.extend_from_slice(&p.to_be_bytes()[1..]));
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = [shot.w.to_be_bytes(), shot.h.to_be_bytes()].concat();
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

/// A PNG this file wrote, back as a shot: 8 bit RGB, rows unfiltered.
pub fn decode(png: &[u8]) -> Option<Shot> {
    let (mut at, mut idat, mut wh) = (8, Vec::new(), (0, 0));
    while at + 8 <= png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().ok()?) as usize;
        let (kind, data) = (&png[at + 4..at + 8], png.get(at + 8..at + 8 + len)?);
        if kind == b"IHDR" {
            let be = |i: usize| u32::from_be_bytes(data[i..i + 4].try_into().expect("4 bytes"));
            wh = (be(0), be(4));
        } else if kind == b"IDAT" {
            idat.extend_from_slice(data);
        }
        at += 12 + len;
    }
    let (w, h) = wh;
    let raw = nonos_inflate::zlib_within(&idat, (w as usize * 3 + 1) * h as usize)?;
    let mut px = Vec::with_capacity((w * h) as usize);
    for row in raw.chunks(w as usize * 3 + 1) {
        if row[0] != 0 {
            return None;
        }
        px.extend(row[1..].chunks(3).map(|c| u32::from_be_bytes([0xFF, c[0], c[1], c[2]])));
    }
    (px.len() == (w * h) as usize).then_some(Shot { w, h, px })
}

/// Write `shot` as `name`.png under BOOT_SHOTS, when it is set.
pub fn save(name: &str, shot: &Shot) {
    let Ok(dir) = std::env::var("BOOT_SHOTS") else { return };
    let out = encode(shot);
    let path = format!("{dir}/{name}_{}x{}.png", shot.w, shot.h);
    std::fs::File::create(path).and_then(|mut f| f.write_all(&out)).expect("written");
}
