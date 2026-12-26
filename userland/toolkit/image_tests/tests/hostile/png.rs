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

//! Hostile PNG files: chunk lengths past the file, a header far larger than
//! any output, a whole image one row larger than the output, two thousand empty IDAT chunks, image data split by another
//! chunk, deflate streams that never finish, reach back before their start,
//! carry broken Huffman tables, or inflate a tiny file into megabytes, and
//! palette indices past the palette.

use super::bits::Bits;
use super::Want;

pub fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

pub fn chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let at = out.len();
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let c = crc32(&out[at..]);
    out.extend_from_slice(&c.to_be_bytes());
}

/* A zlib stream holding `raw` in one stored block. */
pub fn stored(raw: &[u8]) -> Vec<u8> {
    let mut z = std::vec![0x78, 0x01, 1];
    z.extend_from_slice(&(raw.len() as u16).to_le_bytes());
    z.extend_from_slice(&(!(raw.len() as u16)).to_le_bytes());
    z.extend_from_slice(raw);
    z.extend_from_slice(&[0; 4]);
    z
}

fn ihdr(w: u32, h: u32, depth: u8, colour: u8, interlace: u8) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&w.to_be_bytes());
    v.extend_from_slice(&h.to_be_bytes());
    v.extend_from_slice(&[depth, colour, 0, 0, interlace]);
    v
}

/* Signature, IHDR, the chunks in between, then IEND. */
pub fn png(head: Vec<u8>, body: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = std::vec![137, 80, 78, 71, 13, 10, 26, 10];
    chunk(&mut out, b"IHDR", &head);
    body.iter().for_each(|(t, d)| chunk(&mut out, t, d));
    chunk(&mut out, b"IEND", &[]);
    out
}

/* Four rows of four grey-ramp RGB pixels, each row with filter 0. */
fn raw4() -> Vec<u8> {
    (0..4)
        .flat_map(|y| std::iter::once(0).chain((0..12).map(move |i| (y * 40 + i * 5) as u8)))
        .collect()
}

/* One fixed-Huffman block: a zero byte, then `n` copies of length 258 at
 * distance 1, so a few bytes stand for 258 * n. */
fn bomb(n: usize) -> Vec<u8> {
    let mut b = Bits::default();
    b.put(1, 1);
    b.put(1, 2);
    b.code(0x30, 8);
    for _ in 0..n {
        b.code(0xC5, 8);
        b.code(0, 5);
    }
    b.code(0, 7);
    let mut z = std::vec![0x78, 0x01];
    z.extend(b.done());
    z.extend_from_slice(&[0; 4]);
    z
}

/* A fixed-Huffman block: one literal, then a copy at `dist` bytes back,
 * written with distance code 29 and its 13 extra bits. */
fn far(dist: u32) -> Vec<u8> {
    let mut b = Bits::default();
    b.put(1, 1);
    b.put(1, 2);
    b.code(0x30, 8);
    b.code(0b0000001, 7);
    b.code(29, 5);
    b.put(dist - 24577, 13);
    b.code(0, 7);
    let mut z = std::vec![0x78, 0x01];
    z.extend(b.done());
    z
}

pub fn cases() -> Vec<(&'static str, Vec<u8>, Want)> {
    let rgb = || ihdr(4, 4, 8, 2, 0);
    let ok = png(rgb(), &[(b"IDAT", stored(&raw4()))]);
    let mut v: Vec<(&'static str, Vec<u8>, Want)> = std::vec![
        ("base", ok.clone(), Want::Drawn),
        ("signature_only", ok[..8].to_vec(), Want::Refused),
        (
            "header_7fffffff_square",
            png(ihdr(0x7FFF_FFFF, 0x7FFF_FFFF, 8, 6, 0), &[(b"IDAT", stored(&raw4()))]),
            Want::Refused,
        ),
        (
            "header_one_row_past_output",
            png(ihdr(0x7FFF_FFFF, 1, 8, 6, 0), &[(b"IDAT", stored(&raw4()))]),
            Want::Refused,
        ),
        (
            "header_row_fills_output",
            png(ihdr(1 << 16, 1, 16, 6, 0), &[(b"IDAT", stored(&raw4()))]),
            Want::Refused,
        ),
    ];
    let rows: Vec<u8> =
        (0..257).flat_map(|_| std::iter::once(0).chain(std::iter::repeat_n(0x5A, 32))).collect();
    v.push((
        "whole_one_row_past_output",
        png(ihdr(256, 257, 1, 0, 0), &[(b"IDAT", stored(&rows))]),
        Want::Refused,
    ));
    v.push(("header_zero", png(ihdr(0, 4, 8, 2, 0), &[(b"IDAT", stored(&raw4()))]), Want::Refused));
    let mut d = ok.clone();
    d[33..37].copy_from_slice(&0xFFFF_FFFFu32.to_be_bytes());
    v.push(("idat_length_ffffffff", d, Want::Refused));
    let mut body: Vec<(&[u8; 4], Vec<u8>)> = (0..2_000).map(|_| (b"IDAT", Vec::new())).collect();
    body.push((b"IDAT", stored(&raw4())));
    v.push(("idat_two_thousand_empty_first", png(rgb(), &body), Want::Drawn));
    v.push(("no_idat", png(rgb(), &[]), Want::Refused));
    let z = stored(&raw4());
    let split =
        [(b"IDAT", z[..20].to_vec()), (b"tEXt", b"a\0b".to_vec()), (b"IDAT", z[20..].to_vec())];
    v.push(("idat_split_by_text", png(rgb(), &split), Want::Refused));
    v.push((
        "deflate_bomb_one_pixel",
        png(ihdr(1, 1, 8, 0, 0), &[(b"IDAT", bomb(8_000))]),
        Want::Any,
    ));
    v.push((
        "deflate_bomb_short_rows",
        png(ihdr(64, 64, 8, 0, 0), &[(b"IDAT", bomb(4_000))]),
        Want::Any,
    ));
    v.push((
        "deflate_reaches_before_start",
        png(ihdr(64, 64, 8, 0, 0), &[(b"IDAT", far(32_768))]),
        Want::Refused,
    ));
    let mut dynamic = Bits::default();
    dynamic.put(1, 1);
    dynamic.put(2, 2);
    dynamic.put(0, 5);
    dynamic.put(0, 5);
    dynamic.put(15, 4);
    (0..19).for_each(|_| dynamic.put(1, 3));
    let mut z = std::vec![0x78, 0x01];
    z.extend(dynamic.done());
    v.push(("deflate_lengths_oversubscribed", png(rgb(), &[(b"IDAT", z)]), Want::Refused));
    let mut z = stored(&raw4());
    z[5] ^= 0xFF;
    v.push(("stored_length_unchecked", png(rgb(), &[(b"IDAT", z)]), Want::Refused));
    v.push((
        "deflate_block_type_3",
        png(rgb(), &[(b"IDAT", std::vec![0x78, 0x01, 0x07, 0, 0])]),
        Want::Refused,
    ));
    let mut z = std::vec![0x78, 0x01];
    (0..4_000).for_each(|_| z.extend_from_slice(&[0, 0, 0, 0xFF, 0xFF]));
    v.push(("deflate_never_final", png(rgb(), &[(b"IDAT", z)]), Want::Refused));
    let mut raw = raw4();
    raw[0] = 9;
    v.push(("filter_type_9", png(rgb(), &[(b"IDAT", stored(&raw))]), Want::Refused));
    v.push((
        "depth_3_colour_7",
        png(ihdr(4, 4, 3, 7, 0), &[(b"IDAT", stored(&raw4()))]),
        Want::Refused,
    ));
    let pal = |n: usize| (0..n * 3).map(|i| i as u8).collect::<Vec<u8>>();
    let idx: Vec<u8> = (0..4).flat_map(|_| [0u8, 200, 201, 255, 7]).collect();
    v.push((
        "palette_index_past_plte",
        png(ihdr(4, 4, 8, 3, 0), &[(b"PLTE", pal(1)), (b"IDAT", stored(&idx))]),
        Want::Any,
    ));
    v.push((
        "palette_900_entries",
        png(ihdr(4, 4, 8, 3, 0), &[(b"PLTE", pal(300)), (b"IDAT", stored(&idx))]),
        Want::Any,
    ));
    let trns = std::vec![0u8; 4000];
    v.push((
        "trns_longer_than_plte",
        png(ihdr(4, 4, 8, 3, 0), &[(b"PLTE", pal(2)), (b"tRNS", trns), (b"IDAT", stored(&idx))]),
        Want::Any,
    ));
    v.push(("palette_missing", png(ihdr(4, 4, 8, 3, 0), &[(b"IDAT", stored(&idx))]), Want::Any));
    v.push((
        "adam7_tall_one_column",
        png(ihdr(1, 100_000, 8, 0, 1), &[(b"IDAT", stored(&[0; 64]))]),
        Want::Refused,
    ));
    let mut d = ok.clone();
    let n = d.len();
    d[n - 13] ^= 1;
    v.push(("idat_crc_wrong", d, Want::Refused));
    v.push(("not_png", b"GIF89a this is not a PNG file at all".to_vec(), Want::Refused));
    v
}
