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

/* GPOS pair kerning: a face whose kerning lives only in GPOS (Geist) draws
 * a kerned pair tighter than its two glyphs side by side, and a monospace
 * face with no kerning measures as the sum of its glyphs. */
use super::woff2_tests::font;
use crate::browser::fonts::{family_key, ingest_font, measure_text};

fn width(key: u32, s: &str) -> i32 {
    measure_text(key, false, false, s, 200.0, 0.0)
}

#[test]
fn a_gpos_kerned_pair_is_tighter_than_its_glyphs() {
    let key = family_key("kern test geist");
    assert!(ingest_font(key, font("GeistVariable.ttf")));
    for pair in ["To", "Ty", "AV", "Yo"] {
        let (a, b) = pair.split_at(1);
        let (whole, parts) = (width(key, pair), width(key, a) + width(key, b));
        assert!(whole < parts - 2, "{pair}: {whole} against {parts}");
    }
}

#[test]
fn a_face_without_kerning_measures_as_its_glyphs() {
    let key = family_key("kern test mono");
    assert!(ingest_font(key, font("JetBrainsMono-Regular.ttf")));
    let (whole, parts) = (width(key, "To"), width(key, "T") + width(key, "o"));
    assert!((whole - parts).abs() <= 1, "{whole} against {parts}");
}

/// GeistVariable.ttf with its GPOS replaced by one whose single 'kern'
/// feature names `lookups` lookups, each the same lookup of `subtables`
/// pair subtables whose coverage holds no glyph: every pair is looked up
/// in every subtable and found in none, the most work a face can ask for.
fn many_kern_subtables(lookups: u16, subtables: u16) -> Vec<u8> {
    fn put16(v: &mut Vec<u8>, x: u16) {
        v.extend_from_slice(&x.to_be_bytes());
    }
    let mut gpos = Vec::new();
    // Header: version 1.0, ScriptList (none), FeatureList, LookupList.
    let feature_list = 10u16;
    let feature = 2 + 6;
    let lookup_list = feature_list as usize + feature + 4 + 2 * lookups as usize;
    for x in [1, 0, 0, feature_list, lookup_list as u16] {
        put16(&mut gpos, x);
    }
    // FeatureList: one 'kern' record, its table right after.
    put16(&mut gpos, 1);
    gpos.extend_from_slice(b"kern");
    put16(&mut gpos, feature as u16);
    put16(&mut gpos, 0);
    put16(&mut gpos, lookups);
    for i in 0..lookups {
        put16(&mut gpos, i);
    }
    // LookupList: every entry the one lookup just after the list.
    assert_eq!(gpos.len(), lookup_list);
    let lookup = 2 + 2 * lookups as usize;
    put16(&mut gpos, lookups);
    for _ in 0..lookups {
        put16(&mut gpos, lookup as u16);
    }
    // The lookup: type 2, every subtable the one PairPos after it.
    let pair = 6 + 2 * subtables as usize;
    for x in [2, 0, subtables] {
        put16(&mut gpos, x);
    }
    for _ in 0..subtables {
        put16(&mut gpos, pair as u16);
    }
    // PairPos format 1: coverage at 10 (format 1, no glyphs), XAdvance, no sets.
    for x in [1, 10, 4, 0, 0, 1, 0] {
        put16(&mut gpos, x);
    }

    let mut f = font("GeistVariable.ttf");
    let tables = u16::from_be_bytes([f[4], f[5]]) as usize;
    let at = (0..tables).map(|i| 12 + 16 * i).find(|&e| &f[e..e + 4] == b"GPOS").expect("GPOS");
    while f.len() % 4 != 0 {
        f.push(0);
    }
    let start = f.len() as u32;
    f[at + 8..at + 12].copy_from_slice(&start.to_be_bytes());
    f[at + 12..at + 16].copy_from_slice(&(gpos.len() as u32).to_be_bytes());
    f.extend_from_slice(&gpos);
    f
}

#[test]
fn a_face_asking_for_endless_kerning_is_measured_in_bounded_time() {
    let key = family_key("kern test many subtables");
    assert!(ingest_font(key, many_kern_subtables(20_000, 10_000)));
    let start = std::time::Instant::now();
    let w = width(key, "The quick brown fox jumps over the lazy dog");
    let took = start.elapsed();
    assert!(w > 0);
    assert!(took.as_secs_f32() < 2.0, "took {took:?}");
}
