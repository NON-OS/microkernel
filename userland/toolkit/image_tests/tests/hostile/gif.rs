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

//! Hostile GIF files: a logical screen past any output, a frame outside its
//! screen, LZW codes not yet in the table, a table filled and never cleared,
//! code sizes out of range, five thousand extension blocks before the
//! image, two thousand frames, and indices past the colour table.

use super::bits::Bits;
use super::Want;

/* Codes packed at the widths given, as GIF LZW stores them. */
fn lzw(codes: &[(u32, u32)]) -> Vec<u8> {
    let mut b = Bits::default();
    codes.iter().for_each(|&(c, w)| b.put(c, w));
    b.done()
}

fn blocks(data: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    for c in data.chunks(255) {
        v.push(c.len() as u8);
        v.extend_from_slice(c);
    }
    v.push(0);
    v
}

/* A screen with a 4-entry global table, any blocks before the image, then
 * one frame at [left, top, w, h] whose LZW data uses `min` bits. */
fn gif(screen: (u16, u16), before: &[u8], frame: [u16; 4], min: u8, data: &[u8]) -> Vec<u8> {
    let mut g = std::vec::Vec::from(&b"GIF89a"[..]);
    g.extend_from_slice(&screen.0.to_le_bytes());
    g.extend_from_slice(&screen.1.to_le_bytes());
    g.extend_from_slice(&[0xF1, 0, 0]);
    g.extend_from_slice(&[0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255]);
    g.extend_from_slice(before);
    g.push(0x2C);
    frame.iter().for_each(|v| g.extend_from_slice(&v.to_le_bytes()));
    g.extend_from_slice(&[0, min]);
    g.extend(blocks(data));
    g.push(0x3B);
    g
}

/* Sixteen pixels as literals at 3 bits, a clear before every pair so the
 * table never grows to need a fourth bit, then the end code. */
fn sixteen() -> Vec<u8> {
    let mut c = Vec::new();
    (0..16).for_each(|i| {
        if i % 2 == 0 {
            c.push((4, 3));
        }
        c.push((i % 4, 3));
    });
    c.push((5, 3));
    lzw(&c)
}

pub fn cases() -> Vec<(&'static str, Vec<u8>, Want)> {
    let f4 = [0, 0, 4, 4];
    let ok = gif((4, 4), &[], f4, 2, &sixteen());
    let mut v: Vec<(&'static str, Vec<u8>, Want)> = std::vec![
        ("base", ok.clone(), Want::Drawn),
        ("header_only", ok[..13].to_vec(), Want::Refused),
        ("screen_ffff", gif((0xFFFF, 0xFFFF), &[], f4, 2, &sixteen()), Want::Refused),
        ("screen_zero", gif((0, 0), &[], f4, 2, &sixteen()), Want::Any),
        (
            "frame_past_screen",
            gif((4, 4), &[], [0xFFF0, 0xFFF0, 0xFFFF, 0xFFFF], 2, &sixteen()),
            Want::Any,
        ),
        (
            "code_not_in_table",
            gif((4, 4), &[], f4, 2, &lzw(&[(4, 3), (7, 3), (6, 3), (5, 3)])),
            Want::Any,
        ),
    ];
    let mut full = std::vec![(256u32, 9u32)];
    let mut width = 9;
    let mut next = 258;
    for i in 0..8_000u32 {
        full.push((i % 256, width));
        next += 1;
        if next == (1 << width) && width < 12 {
            width += 1;
        }
    }
    v.push((
        "table_full_never_cleared",
        gif((64, 64), &[], [0, 0, 64, 64], 8, &lzw(&full)),
        Want::Any,
    ));
    v.push(("code_size_0", gif((4, 4), &[], f4, 0, &sixteen()), Want::Any));
    v.push(("code_size_12", gif((4, 4), &[], f4, 12, &sixteen()), Want::Refused));
    v.push(("code_size_255", gif((4, 4), &[], f4, 255, &sixteen()), Want::Refused));
    let mut ext = Vec::new();
    (0..5_000).for_each(|_| ext.extend_from_slice(&[0x21, 0xFE, 1, b'x', 0]));
    v.push(("extensions_five_thousand", gif((4, 4), &ext, f4, 2, &sixteen()), Want::Drawn));
    let mut frames = ok[..ok.len() - 1].to_vec();
    let one = &ok[25..ok.len() - 1];
    (0..2_000).for_each(|_| frames.extend_from_slice(one));
    frames.push(0x3B);
    v.push(("frames_two_thousand", frames, Want::Drawn));
    let idx = lzw(&[(4, 3), (3, 3), (3, 3), (3, 3), (5, 3)]);
    v.push(("index_past_table", gif((4, 4), &[], [0, 0, 1, 3], 2, &idx), Want::Any));
    let mut no_end = ok.clone();
    no_end.truncate(no_end.len() - 2);
    v.push(("no_terminator", no_end, Want::Any));
    v.push(("no_image", [&ok[..25], &[0x3B][..]].concat(), Want::Refused));
    v.push(("unknown_block", [&ok[..25], &[0x99, 0x3B][..]].concat(), Want::Refused));
    v
}
