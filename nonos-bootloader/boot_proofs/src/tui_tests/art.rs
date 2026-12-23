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

//! The art decoder against a small scene make_art.py wrote, its source pixels
//! beside it, and against damage: no truncation, bit flip or forged header
//! gives a panic, a short picture or more memory than the body can fill.

use crate::tui::nxa::decode;

const SCENE: &[u8] = include_bytes!("fixture/scene.nxa");
const SOURCE: &[u8] = include_bytes!("fixture/scene.rgb");
const HEAD: usize = 140;

/// A small xorshift, so the damage is the same on every run.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

#[test]
fn a_scene_decodes_close_to_its_source() {
    let a = decode(SCENE).expect("the scene decodes");
    assert_eq!((a.w, a.h, a.px.len()), (50, 37, 50 * 37));
    let mut sum = 0u64;
    for (p, s) in a.px.iter().zip(SOURCE.chunks(3)) {
        assert_eq!(p >> 24, 0xFF, "opaque");
        for (shift, &want) in [16, 8, 0].into_iter().zip(s) {
            let d = (p >> shift & 0xFF) as i64 - want as i64;
            sum += (d * d) as u64;
        }
    }
    let mse = sum as f64 / SOURCE.len() as f64;
    assert!(mse < 400.0, "mean square error {mse}");
}

#[test]
fn every_truncation_and_every_extra_byte_is_refused() {
    for cut in 0..SCENE.len() {
        assert!(decode(&SCENE[..cut]).is_none(), "cut at {cut}");
        if cut >= HEAD {
            let mut f = SCENE[..cut].to_vec();
            f[136..140].copy_from_slice(&((cut - HEAD) as u32).to_le_bytes());
            assert!(decode(&f).is_none(), "cut at {cut} with an honest length");
        }
    }
    let mut long = SCENE.to_vec();
    long.push(0);
    assert!(decode(&long).is_none());
    let n = (long.len() - HEAD) as u32;
    long[136..140].copy_from_slice(&n.to_le_bytes());
    assert!(decode(&long).is_none(), "a body with a byte no block read");
}

#[test]
fn forged_headers_are_refused() {
    let cases: [(usize, &[u8]); 8] = [
        (0, b"NXB1"),
        (4, &[0, 0]),
        (6, &[0, 0]),
        (4, &7681u16.to_le_bytes()),
        (6, &4321u16.to_le_bytes()),
        (8, &[0]),
        (72, &[0]),
        (136, &[0xFF; 4]),
    ];
    for (at, v) in cases {
        let mut f = SCENE.to_vec();
        f[at..at + v.len()].copy_from_slice(v);
        assert!(decode(&f).is_none(), "forged {v:?} at {at}");
    }
    let mut f = SCENE.to_vec();
    f[4..8].copy_from_slice(&[0x00, 0x1E, 0xE0, 0x10]);
    assert!(decode(&f).is_none(), "8K claimed by a body of {} bytes", SCENE.len() - HEAD);
}

#[test]
fn every_bit_flip_and_two_thousand_mutants_are_whole_or_refused() {
    let whole = |f: &[u8]| {
        if let Some(a) = decode(f) {
            assert_eq!(a.px.len(), a.w * a.h);
        }
    };
    for bit in 0..SCENE.len() * 8 {
        let mut f = SCENE.to_vec();
        f[bit / 8] ^= 1 << (bit % 8);
        whole(&f);
    }
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..2_000 {
        let mut f = SCENE.to_vec();
        for _ in 0..1 + r.below(16) {
            let at = r.below(f.len());
            f[at] = r.below(256) as u8;
        }
        whole(&f);
    }
}

#[test]
fn the_largest_levels_stay_in_range() {
    /* Every quantiser at 255: the dequantised levels meet the clamp. */
    let mut f = SCENE.to_vec();
    f[8..136].fill(255);
    assert!(decode(&f).is_some());
}
