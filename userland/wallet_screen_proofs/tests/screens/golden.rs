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

//! A frame against its golden in tests/goldens: within one pixel in twenty
//! thousand off by more than 8 in a channel. The wallet draws small text,
//! so a changed word moves a few hundred pixels of a 1080p frame; the
//! tolerance of setup_screen_proofs would let it through.

use crate::png::{decode, encode};
use crate::shot::Shot;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/goldens");

pub fn check(name: &str, shot: &Shot) {
    let path = format!("{DIR}/{name}_{}x{}.png", shot.w, shot.h);
    if std::env::var("WALLET_GOLDEN").is_ok_and(|v| v == "update") {
        std::fs::create_dir_all(DIR).expect("the goldens directory");
        std::fs::write(&path, encode(shot)).expect("written");
        return;
    }
    let bytes =
        std::fs::read(&path).unwrap_or_else(|_| panic!("no golden {path}: WALLET_GOLDEN=update"));
    if same(&bytes, shot) {
        return;
    }
    let gold = decode(&bytes).expect("a golden this harness wrote");
    assert_eq!((gold.w, gold.h), (shot.w, shot.h), "{name}: size");
    let channel = |p: u32, q: u32, s: u32| ((p >> s) & 0xFF).abs_diff((q >> s) & 0xFF);
    let off = gold
        .px
        .iter()
        .zip(&shot.px)
        .filter(|(&p, &q)| [0, 8, 16].iter().any(|&s| channel(p, q, s) > 8))
        .count();
    assert!(off * 20_000 <= shot.px.len(), "{name}: {off} pixels off the golden");
}

/// Whether the rows of the golden `png` hold exactly the pixels of `shot`:
/// most frames are, and this reads them in one pass over its bytes.
fn same(png: &[u8], shot: &Shot) -> bool {
    let (mut at, mut idat, mut wh) = (8, Vec::new(), (0, 0));
    while let (Some(len), Some(kind)) = (png.get(at..at + 4), png.get(at + 4..at + 8)) {
        let len = u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
        let Some(data) = png.get(at + 8..at + 8 + len) else { return false };
        match kind {
            b"IHDR" if len >= 8 => wh = (be(&data[..4]), be(&data[4..8])),
            b"IDAT" => idat.extend_from_slice(data),
            _ => {}
        }
        at += 12 + len;
    }
    let (w, h) = (shot.w as usize, shot.h as usize);
    if wh != (shot.w, shot.h) {
        return false;
    }
    let Some(raw) = nonos_inflate::zlib_within(&idat, (w * 3 + 1) * h) else { return false };
    if raw.len() != (w * 3 + 1) * h {
        return false;
    }
    let (mut i, mut j) = (0, 0);
    while j < shot.px.len() {
        if j % w == 0 {
            if raw[i] != 0 {
                return false;
            }
            i += 1;
        }
        let p = shot.px[j];
        if raw[i] as u32 != (p >> 16) & 0xFF
            || raw[i + 1] as u32 != (p >> 8) & 0xFF
            || raw[i + 2] as u32 != p & 0xFF
        {
            return false;
        }
        (i, j) = (i + 3, j + 1);
    }
    true
}

fn be(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}
