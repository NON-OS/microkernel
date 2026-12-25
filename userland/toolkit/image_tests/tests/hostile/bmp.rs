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

//! Hostile BMP files: sizes past any output or negative to the limit, a
//! whole file one row larger than the output, depths
//! no format has, pixel data or a palette past the end of the file, masks of
//! nothing, and a header that claims to be four gigabytes long (read past only by
//! a palette, which must then be refused).

use super::Want;

/* A file header and a 40-byte info header, then `rest` (palette, pixels). */
fn bmp(w: i32, h: i32, bpp: u16, compression: u32, used: u32, rest: &[u8]) -> Vec<u8> {
    let mut v = std::vec::Vec::from(&b"BM"[..]);
    let off = 14 + 40 + if bpp <= 8 { 4 * used.min(256) as usize } else { 0 };
    v.extend_from_slice(&((54 + rest.len()) as u32).to_le_bytes());
    v.extend_from_slice(&[0; 4]);
    v.extend_from_slice(&(off as u32).to_le_bytes());
    v.extend_from_slice(&40u32.to_le_bytes());
    v.extend_from_slice(&w.to_le_bytes());
    v.extend_from_slice(&h.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&bpp.to_le_bytes());
    v.extend_from_slice(&compression.to_le_bytes());
    v.extend_from_slice(&[0; 12]);
    v.extend_from_slice(&used.to_le_bytes());
    v.extend_from_slice(&[0; 4]);
    v.extend_from_slice(rest);
    v
}

pub fn cases() -> Vec<(&'static str, Vec<u8>, Want)> {
    let px: Vec<u8> = (0..16).map(|i| i * 15).collect();
    let ok = bmp(2, 2, 24, 0, 0, &px);
    let mut v: Vec<(&'static str, Vec<u8>, Want)> = Vec::new();
    v.push(("base", ok.clone(), Want::Drawn));
    v.push(("magic_only", ok[..2].to_vec(), Want::Refused));
    v.push(("width_7fffffff", bmp(0x7FFF_FFFF, 2, 24, 0, 0, &px), Want::Refused));
    v.push(("height_i32_min", bmp(2, i32::MIN, 24, 0, 0, &px), Want::Refused));
    v.push(("width_negative", bmp(-2, 2, 24, 0, 0, &px), Want::Refused));
    v.push(("size_past_output", bmp(4096, 4096, 24, 0, 0, &px), Want::Refused));
    let rows = std::vec![0x5A; 32 * 257];
    v.push((
        "whole_one_row_past_output",
        bmp(256, 257, 1, 0, 2, &[[0, 0, 0, 0, 255, 255, 255, 0].as_slice(), &rows].concat()),
        Want::Refused,
    ));
    v.push(("depth_0", bmp(2, 2, 0, 0, 0, &px), Want::Refused));
    v.push(("depth_7", bmp(2, 2, 7, 0, 0, &px), Want::Refused));
    v.push(("depth_64", bmp(2, 2, 64, 0, 0, &px), Want::Refused));
    let mut d = ok.clone();
    d[10..14].copy_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
    v.push(("pixels_past_end", d, Want::Refused));
    v.push(("palette_count_ffffffff", bmp(2, 2, 8, 0, 0xFFFF_FFFF, &px), Want::Any));
    v.push((
        "index_past_palette",
        bmp(2, 2, 8, 0, 1, &[0, 0, 0, 0, 9, 200, 0, 0, 255, 255, 0, 0]),
        Want::Any,
    ));
    let mut masks = std::vec![0u8; 12];
    masks.extend_from_slice(&px);
    v.push(("bitfield_masks_zero", bmp(2, 2, 32, 3, 0, &masks), Want::Any));
    v.push(("run_length_8", bmp(2, 2, 8, 1, 0, &[0, 255, 0, 255, 0, 1]), Want::Refused));
    let mut d = ok.clone();
    d[14..18].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    v.push(("info_header_ffffffff", d, Want::Any));
    let mut d = bmp(2, 2, 8, 0, 2, &[0; 24]);
    d[14..18].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    v.push(("info_header_ffffffff_paletted", d, Want::Refused));
    v
}
