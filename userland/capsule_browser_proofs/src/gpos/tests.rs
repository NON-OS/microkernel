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
//! The GPOS readers find the kerning of the faces the desktop ships, and
//! hold a face that names far more lookups than any font uses to their
//! bounds, reading nothing past its bytes.

use super::{kern_lookups, kern_units, MAX_LOOKUPS, MAX_SUBTABLES};

const GEIST: &[u8] = include_bytes!("../../../toolkit/assets/fonts/Geist-Regular.ttf");
const NOTO: &[u8] = include_bytes!("../../../toolkit/assets/fonts/NotoSans-Regular.ttf");

fn kerned_pairs(font: &[u8]) -> usize {
    let lookups = kern_lookups(font);
    let mut n = 0;
    for a in 0..300u16 {
        for b in 0..300u16 {
            if kern_units(font, &lookups, a, b) != 0 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn the_shipped_faces_are_kerned_from_their_gpos() {
    for (name, font) in [("Geist", GEIST), ("Noto Sans", NOTO)] {
        let lookups = kern_lookups(font);
        assert!(!lookups.is_empty(), "{name} names kern lookups");
        assert!(kerned_pairs(font) > 0, "{name} kerns some pair of its first glyphs");
    }
}

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// An sfnt of one GPOS table whose FeatureList holds `features` 'kern'
/// features, each naming every lookup of a LookupList of `lookups`
/// PairPos lookups, each of `subs` subtables at the same empty PairPos.
fn greedy(features: u16, lookups: u16, subs: u16) -> Vec<u8> {
    let gpos = 12 + 16;
    let mut t = Vec::new();
    // GPOS header: version 1.0, ScriptList, FeatureList, LookupList.
    be16(&mut t, 1);
    be16(&mut t, 0);
    be16(&mut t, 0);
    let feature_list = 10usize;
    be16(&mut t, feature_list as u16);
    be16(&mut t, 0);
    // FeatureList: every record points at one Feature table.
    be16(&mut t, features);
    let feature_at = 2 + 6 * features as usize;
    for _ in 0..features {
        t.extend_from_slice(b"kern");
        be16(&mut t, feature_at as u16);
    }
    be16(&mut t, 0);
    be16(&mut t, lookups);
    for i in 0..lookups {
        be16(&mut t, i);
    }
    let lookup_list = t.len();
    t[8..10].copy_from_slice(&(lookup_list as u16).to_be_bytes());
    be16(&mut t, lookups);
    let lookup_at = 2 + 2 * lookups as usize;
    for _ in 0..lookups {
        be16(&mut t, lookup_at as u16);
    }
    // One Lookup, type 2, `subs` subtables all at one PairPos format 1
    // whose coverage lists no glyph.
    be16(&mut t, 2);
    be16(&mut t, 0);
    be16(&mut t, subs);
    let pair_at = 6 + 2 * subs as usize;
    for _ in 0..subs {
        be16(&mut t, pair_at as u16);
    }
    be16(&mut t, 1);
    be16(&mut t, 12);
    be16(&mut t, 4);
    be16(&mut t, 0);
    be16(&mut t, 0);
    be16(&mut t, 0);
    be16(&mut t, 1);
    be16(&mut t, 0);
    let mut font = Vec::new();
    font.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    be16(&mut font, 1);
    font.extend_from_slice(&[0; 6]);
    font.extend_from_slice(b"GPOS");
    font.extend_from_slice(&[0; 4]);
    font.extend_from_slice(&(gpos as u32).to_be_bytes());
    font.extend_from_slice(&(t.len() as u32).to_be_bytes());
    font.extend_from_slice(&t);
    font
}

#[test]
fn a_face_naming_thousands_of_lookups_is_held_to_the_bounds() {
    let font = greedy(4000, 2000, 2000);
    let lookups = kern_lookups(&font);
    assert!(lookups.len() <= MAX_LOOKUPS, "{} lookups", lookups.len());
    let subs: usize = lookups.iter().map(Vec::len).sum();
    assert!(subs <= MAX_SUBTABLES, "{subs} subtables");
    assert!(!lookups.is_empty(), "the face does name pair lookups");
    assert_eq!(kern_units(&font, &lookups, 1, 2), 0);
}

#[test]
fn every_cut_of_a_face_reads_nothing_past_its_bytes() {
    // Reads past the end are None, so a face cut anywhere kerns less, or
    // not at all, and never reads out of bounds.
    let full = greedy(3, 3, 3);
    for len in 0..full.len() {
        let cut = &full[..len];
        let lookups = kern_lookups(cut);
        let _ = kern_units(cut, &lookups, 1, 2);
    }
    let lookups = kern_lookups(GEIST);
    for len in (0..GEIST.len()).step_by(997) {
        let _ = kern_units(&GEIST[..len], &lookups, 36, 57);
    }
}
