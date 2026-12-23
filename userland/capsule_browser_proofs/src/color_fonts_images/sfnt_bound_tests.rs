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

//! A raw face installs only when its table directory and every table it
//! names lie inside it: a table running past the face's end, a table inside
//! the directory, no tables, more than the bound, or a collection is refused.

use super::woff2_tests::font;
use crate::browser::fonts::{family_key, ingest_font};

const FACE: &str = "JetBrainsMono-Regular.ttf";
/// The directory record of `gasp`, the eighth table of the face.
const GASP: usize = 12 + 7 * 16;

fn set_u32(face: &mut [u8], at: usize, v: u32) {
    face[at..at + 4].copy_from_slice(&v.to_be_bytes());
}

#[test]
fn a_face_installs_only_inside_its_own_bytes() {
    assert!(
        ingest_font(family_key("sfnt bound shipped"), font(FACE)),
        "the face as shipped installs"
    );
    let key = family_key("sfnt bound refused");
    let mut long = font(FACE);
    let len = long.len() as u32;
    set_u32(&mut long, GASP + 12, len);
    assert!(!ingest_font(key, long), "a table past the end of the face");
    let mut wide = font(FACE);
    set_u32(&mut wide, GASP + 12, u32::MAX);
    assert!(!ingest_font(key, wide), "a table length that wraps a sum");
    let mut inside = font(FACE);
    set_u32(&mut inside, GASP + 8, 12);
    assert!(!ingest_font(key, inside), "a table inside the directory");
    let mut none = font(FACE);
    none[4..6].copy_from_slice(&0u16.to_be_bytes());
    assert!(!ingest_font(key, none), "no tables");
    let mut many = font(FACE);
    many[4..6].copy_from_slice(&65u16.to_be_bytes());
    assert!(!ingest_font(key, many), "more tables than the bound");
    let mut collection = font(FACE);
    collection[..4].copy_from_slice(b"ttcf");
    assert!(!ingest_font(key, collection), "a collection");
}
