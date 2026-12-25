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

//! The decoder counts the runs first and fills only the runs of a colour;
//! this holds it to the decoder that expanded and checked every pixel, kept
//! here, over the baked art and over bytes cut, flipped and given runs of
//! none.

use nonos_scene::npx::{Bad, Image};

fn reference(b: &[u8]) -> Result<Image, Bad> {
    if b.get(..4) != Some(&b"NPX1"[..]) {
        return Err(Bad::Magic);
    }
    let byte = |k: usize| b.get(k).copied().ok_or(Bad::Short);
    let word =
        |k: usize| -> Result<usize, Bad> { Ok(byte(k)? as usize | (byte(k + 1)? as usize) << 8) };
    let (w, h, frames, n) = (word(4)?, word(6)?, byte(8)? as usize, byte(9)? as usize);
    let rgb = b.get(10..10 + 3 * n).ok_or(Bad::Short)?;
    let pal: Vec<[u8; 3]> = rgb.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let mut k = 10 + 3 * n;
    let dark = match byte(k)? {
        0 => Vec::new(),
        _ => b.get(k + 1..k + 1 + n).ok_or(Bad::Short)?.to_vec(),
    };
    k += 1 + dark.len();
    let mut idx = Vec::new();
    for pair in b[k..].chunks(2) {
        let [run, i] = pair else { return Err(Bad::Short) };
        idx.extend(core::iter::repeat_n(*i, *run as usize));
    }
    if frames == 0 || idx.len() != w * h || w % frames != 0 {
        return Err(Bad::Size);
    }
    let past = |i: u8| n > 0 && i as usize > n;
    if idx.iter().any(|&i| past(i)) || dark.iter().any(|&i| i == 0 || past(i)) {
        return Err(Bad::Index);
    }
    Ok(Image { w, h, frames, pal, dark, idx })
}

fn same(b: &[u8]) {
    match (Image::read(b), reference(b)) {
        (Ok(a), Ok(r)) => {
            assert_eq!((a.w, a.h, a.frames), (r.w, r.h, r.frames));
            assert!(a.pal == r.pal && a.dark == r.dark && a.idx == r.idx);
        }
        (Err(a), Err(r)) => assert_eq!(a, r),
        (a, r) => panic!("read {:?}, reference {:?}", a.err(), r.err()),
    }
}

fn art() -> Vec<Vec<u8>> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/art/city/original");
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    all.retain(|p| p.extension().is_some_and(|e| e == "npx"));
    all.sort();
    assert!(!all.is_empty());
    all.iter().map(|p| std::fs::read(p).unwrap()).collect()
}

#[test]
fn the_baked_art_decodes_as_before() {
    for b in art() {
        same(&b);
    }
}

#[test]
fn bytes_cut_flipped_or_given_runs_of_none_answer_as_before() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let small = b"NPX1\x03\x00\x01\x00\x01\x02\xff\x00\x00\x00\x00\xff\x00\x01\x00\x01\x01\x01\x02"
        .to_vec();
    for base in art().into_iter().take(4).chain([small]) {
        for _ in 0..300 {
            let mut b = base.clone();
            match next() % 4 {
                0 => b.truncate(next() as usize % b.len()),
                1 => {
                    let at = next() as usize % b.len();
                    b[at] ^= 1 << (next() % 8);
                }
                2 => b.extend([0, (next() % 256) as u8]),
                _ => {
                    let at = 10 + next() as usize % (b.len() - 10);
                    b[at] = 0;
                }
            }
            same(&b);
        }
    }
}
