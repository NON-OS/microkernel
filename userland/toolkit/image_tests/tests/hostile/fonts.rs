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

//! Hostile TrueType faces: a directory that runs past the file, tables whose
//! length or offset is out of the file, composite glyphs that loop or nest
//! deep, an outline far larger than any screen, a cmap that names glyphs the
//! face does not have, and counts the tables cannot back.

use super::sfnt::{assemble, base, cmap, composite, entry, face, maxp, poke32, set, square};
use super::Want;

pub fn cases() -> Vec<(&'static str, Vec<u8>, Want)> {
    let ok = assemble(&base());
    let mut v: Vec<(&'static str, Vec<u8>, Want)> = Vec::new();
    v.push(("base", ok.clone(), Want::Drawn));
    v.push(("empty", Vec::new(), Want::Refused));
    v.push(("cut_in_directory", ok[..40].to_vec(), Want::Refused));
    let mut d = ok.clone();
    d[4..6].copy_from_slice(&0xFFFFu16.to_be_bytes());
    v.push(("tables_ffff", d, Want::Refused));
    for (name, tag) in [
        ("glyf_length_ffffffff", b"glyf"),
        ("loca_length_ffffffff", b"loca"),
        ("cmap_length_ffffffff", b"cmap"),
        ("hmtx_length_ffffffff", b"hmtx"),
        ("head_length_ffffffff", b"head"),
    ] {
        let mut d = ok.clone();
        let e = entry(&d, tag);
        poke32(&mut d, e + 12, 0xFFFF_FFFF);
        v.push((name, d, Want::Any));
    }
    let mut d = ok.clone();
    let e = entry(&d, b"glyf");
    poke32(&mut d, e + 8, 0x7FFF_FFF0);
    v.push(("glyf_offset_past_end", d, Want::Any));
    let sq = || square(50, 0, 450, 700);
    let one = |g: Vec<Vec<u8>>| assemble(&face(&g, 1000));
    v.push(("composite_self", one(std::vec![Vec::new(), composite(&[1]), sq()]), Want::Any));
    v.push((
        "composite_pair",
        one(std::vec![Vec::new(), composite(&[2]), composite(&[1])]),
        Want::Any,
    ));
    let mut chain = std::vec![Vec::new()];
    (1..400u16).for_each(|g| chain.push(composite(&[g + 1])));
    chain.push(sq());
    v.push(("composite_chain_400", one(chain), Want::Any));
    let mut wide = std::vec![Vec::new(), composite(&[2; 2000]), sq()];
    v.push(("composite_wide_2000", one(wide.clone()), Want::Any));
    wide[1] = composite(&[1; 2000]);
    v.push(("composite_wide_self", one(wide), Want::Any));
    let huge = std::vec![Vec::new(), square(-32768, -32768, 32767, 32767), sq()];
    v.push(("outline_huge_em_16", assemble(&face(&huge, 16)), Want::Any));
    let mut t = base();
    set(&mut t, b"cmap", cmap(&[(0, 0x10_FFFF, 0)]));
    v.push(("cmap_every_char_past_glyphs", assemble(&t), Want::Any));
    let mut t = base();
    set(&mut t, b"cmap", cmap(&[(0x41, 0x5A, 0xFFF0), (0x30, 0x20, 1)]));
    v.push(("cmap_ids_wrap", assemble(&t), Want::Any));
    let mut t = base();
    set(&mut t, b"maxp", maxp(0xFFFF));
    v.push(("maxp_glyphs_ffff", assemble(&t), Want::Any));
    let mut t = base();
    set(&mut t, b"maxp", maxp(0));
    v.push(("glyphs_zero", assemble(&t), Want::Refused));
    let mut t = base();
    set(&mut t, b"hhea", super::sfnt::hhea(0xFFFF));
    v.push(("hmetrics_ffff", assemble(&t), Want::Any));
    let mut d = ok.clone();
    let l = u32::from_be_bytes(d[entry(&d, b"loca") + 8..][..4].try_into().unwrap()) as usize;
    poke32(&mut d, l + 4, 0x40);
    poke32(&mut d, l + 8, 0x10);
    v.push(("loca_backwards", d.clone(), Want::Any));
    poke32(&mut d, l + 8, 0x7FFF_FFFF);
    v.push(("loca_past_glyf", d, Want::Any));
    let mut unbacked = Vec::new();
    [1i16, 0, 0, 500, 500, -2, 0]
        .iter()
        .for_each(|&b| unbacked.extend_from_slice(&b.to_be_bytes()));
    v.push(("points_unbacked", one(std::vec![Vec::new(), unbacked, sq()]), Want::Any));
    let mut many = Vec::new();
    [0x7FFFi16, 0, 0, 500, 500].iter().for_each(|&b| many.extend_from_slice(&b.to_be_bytes()));
    v.push(("contours_7fff_no_data", one(std::vec![Vec::new(), many, sq()]), Want::Any));
    v.push(("units_per_em_zero", assemble(&face(&[Vec::new(), sq()], 0)), Want::Refused));
    let mut ttc = std::vec::Vec::from(&b"ttcf"[..]);
    ttc.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    v.push(("collection_points_at_itself", ttc, Want::Refused));
    v
}
