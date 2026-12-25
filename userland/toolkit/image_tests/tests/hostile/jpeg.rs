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

//! Hostile JPEG files, each a change to the baseline 16x16 fixture: a frame
//! past any output or of no size, segment lengths of zero and one (a reader
//! that steps back by them loops), four thousand APP segments, eight
//! thousand fill bytes, Huffman counts that oversubscribe, tables and
//! components that are not there, sampling no frame has, a restart interval
//! with no restarts, and a progressive frame of twelve hundred scans.

use super::Want;

pub fn seed() -> Vec<u8> {
    std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/edge16.jpg"))
        .expect("edge16.jpg")
}

/* Offset of the first segment with marker `m`. */
fn at(d: &[u8], m: u8) -> usize {
    (2..d.len() - 1).find(|&i| d[i] == 0xFF && d[i + 1] == m).expect("marker in seed")
}

/* The seed with `seg` placed right after SOI. */
fn after_soi(seg: &[u8]) -> Vec<u8> {
    let d = seed();
    [&d[..2], seg, &d[2..]].concat()
}

fn poke(m: u8, off: usize, bytes: &[u8]) -> Vec<u8> {
    let mut d = seed();
    let i = at(&d, m) + off;
    d[i..i + bytes.len()].copy_from_slice(bytes);
    d
}

pub fn cases() -> Vec<(&'static str, Vec<u8>, Want)> {
    let ok = seed();
    let mut v: Vec<(&'static str, Vec<u8>, Want)> = Vec::new();
    v.push(("base", ok.clone(), Want::Drawn));
    v.push(("soi_only", ok[..2].to_vec(), Want::Refused));
    v.push(("frame_ffff", poke(0xC0, 5, &[0xFF, 0xFF, 0xFF, 0xFF]), Want::Refused));
    v.push(("frame_zero", poke(0xC0, 5, &[0, 0, 0, 0]), Want::Refused));
    v.push(("segment_length_0", after_soi(&[0xFF, 0xE1, 0, 0]), Want::Refused));
    v.push(("segment_length_1", after_soi(&[0xFF, 0xE1, 0, 1]), Want::Refused));
    v.push(("segment_length_past_end", after_soi(&[0xFF, 0xE1, 0xFF, 0xFF]), Want::Refused));
    let apps: Vec<u8> = (0..4_000).flat_map(|_| [0xFF, 0xE1, 0, 2]).collect();
    v.push(("app_four_thousand", after_soi(&apps), Want::Drawn));
    let mut fill = std::vec![0xFF; 8_000];
    fill.extend_from_slice(&[0xFF, 0xFE, 0, 3, b'x']);
    v.push(("fill_bytes_eight_thousand", after_soi(&fill), Want::Any));
    v.push(("huffman_oversubscribed", poke(0xC4, 5, &[3, 3, 3, 3]), Want::Refused));
    v.push(("huffman_counts_ff", poke(0xC4, 5, &[0xFF; 16]), Want::Refused));
    v.push(("quant_table_15", poke(0xDB, 4, &[0x0F]), Want::Refused));
    v.push(("quant_16_bit_past_segment", poke(0xDB, 4, &[0x10]), Want::Refused));
    v.push(("scan_component_unknown", poke(0xDA, 5, &[0x77]), Want::Refused));
    v.push(("scan_components_4", poke(0xDA, 4, &[4]), Want::Refused));
    v.push(("frame_components_255", poke(0xC0, 9, &[255]), Want::Refused));
    v.push(("sampling_zero", poke(0xC0, 11, &[0x00]), Want::Refused));
    v.push(("sampling_five", poke(0xC0, 11, &[0x55]), Want::Refused));
    v.push(("restart_every_unit_no_markers", after_soi(&[0xFF, 0xDD, 0, 4, 0, 1]), Want::Any));
    v.push(("restart_interval_zero", after_soi(&[0xFF, 0xDD, 0, 4, 0, 0]), Want::Any));
    let mut d = ok.clone();
    d.truncate(d.len() - 2);
    v.push(("no_eoi", d, Want::Any));
    let mut d = ok.clone();
    let sos = at(&d, 0xDA);
    let sof = at(&d, 0xC0);
    d[sof + 1] = 0xC2;
    let seg = d[sos..sos + 2 + 12].to_vec();
    let mut scan = seg.clone();
    let n = scan.len();
    scan[n - 3..].copy_from_slice(&[0, 0, 0]);
    scan.extend_from_slice(&[0x00, 0x00]);
    let flood: Vec<u8> = (0..1_200).flat_map(|_| scan.clone()).collect();
    let d = [&d[..sos], &flood[..], &d[d.len() - 2..]].concat();
    v.push(("progressive_twelve_hundred_scans", d, Want::Any));
    v.push(("not_jpeg", b"\x89PNG not a JPEG".to_vec(), Want::Refused));
    v
}
