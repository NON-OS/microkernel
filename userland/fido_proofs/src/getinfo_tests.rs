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

//! A GetInfo answer yields the versions its key names, and nothing a key
//! could send instead makes the reader panic, loop long, recurse deep or
//! hand out bytes outside the answer.

use crate::cbor::{head, item_len};
use crate::getinfo::{versions, MAX_VERSIONS};

/// A text string, short form.
fn text(s: &str) -> Vec<u8> {
    let mut v = vec![0x60 | s.len() as u8];
    v.extend(s.as_bytes());
    v
}

/// status 0, then {1: names, 3: a 16-byte AAGUID, 4: {"rk": true}}.
pub(crate) fn answer(names: &[&str]) -> Vec<u8> {
    let mut v = vec![0x00, 0xA3, 0x01, 0x80 | names.len() as u8];
    names.iter().for_each(|n| v.extend(text(n)));
    v.extend([0x03, 0x50]);
    v.extend([0xAB; 16]);
    v.extend([0x04, 0xA1]);
    v.extend(text("rk"));
    v.push(0xF5);
    v
}

fn names(a: &[u8]) -> Option<Vec<Vec<u8>>> {
    versions(a).map(|v| v.list[..v.n].iter().map(|s| s.to_vec()).collect())
}

#[test]
fn a_key_answer_gives_its_versions() {
    let got = names(&answer(&["U2F_V2", "FIDO_2_0", "FIDO_2_1"])).unwrap();
    assert_eq!(got, [b"U2F_V2".to_vec(), b"FIDO_2_0".to_vec(), b"FIDO_2_1".to_vec()]);
}

#[test]
fn versions_after_other_keys_are_found_and_a_map_without_them_names_none() {
    let mut a = vec![0x00, 0xA2, 0x03, 0x50];
    a.extend([1; 16]);
    a.extend([0x01, 0x81]);
    a.extend(text("FIDO_2_1"));
    assert_eq!(names(&a).unwrap(), [b"FIDO_2_1".to_vec()]);
    assert_eq!(names(&[0x00, 0xA1, 0x05, 0x19, 0x04, 0x00]).unwrap().len(), 0);
}

#[test]
fn more_versions_than_kept_are_cut_at_the_limit() {
    let many: Vec<String> = (0..12).map(|i| format!("V{i}")).collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(names(&answer(&refs)).unwrap().len(), MAX_VERSIONS);
}

#[test]
fn what_is_not_a_good_answer_is_refused() {
    let good = answer(&["FIDO_2_0"]);
    let mut failed = good.clone();
    failed[0] = 0x2E;
    assert!(names(&failed).is_none(), "a failure status was read");
    assert!(names(&[]).is_none() && names(&[0x00]).is_none());
    assert!(names(&[0x00, 0x81, 0x01]).is_none(), "an array taken for the map");
    for cut in 1..good.len() {
        assert!(names(&good[..cut]).is_none(), "cut at {cut} was read");
    }
    assert!(names(&[0x00, 0xA1, 0x01, 0x81, 0x01]).is_none(), "a number taken for a name");
    assert!(names(&[0x00, 0xBF, 0x01, 0x80, 0xFF]).is_none(), "an indefinite map was read");
}

#[test]
fn counts_and_nesting_from_the_key_are_bounded() {
    let mut huge = vec![0x00, 0xBB];
    huge.extend([0xFF; 8]);
    assert!(names(&huge).is_none(), "a map of 2^64 entries was walked");
    let mut deep = vec![0x00, 0xA1, 0x05];
    deep.extend([0x81; 64]);
    deep.push(0x00);
    assert!(names(&deep).is_none(), "nesting past DEPTH was followed");
    assert_eq!(item_len(&[0x5A, 0xFF, 0xFF, 0xFF, 0xFF], 0), None, "a byte string past the bytes");
}

#[test]
fn heads_take_their_argument_sizes_and_refuse_the_rest() {
    assert_eq!(head(&[0x17]).map(|h| (h.major, h.arg, h.len)), Some((0, 23, 1)));
    assert_eq!(head(&[0x18, 0xFE]).map(|h| (h.arg, h.len)), Some((0xFE, 2)));
    assert_eq!(head(&[0x39, 0x01, 0x02]).map(|h| (h.major, h.arg, h.len)), Some((1, 0x102, 3)));
    assert_eq!(head(&[0x1A, 0, 0, 1, 0]).map(|h| h.arg), Some(0x100));
    assert_eq!(head(&[0x1B, 0, 0, 0, 0, 0, 0, 0, 7]).map(|h| (h.arg, h.len)), Some((7, 9)));
    for info in 28..=31u8 {
        assert_eq!(head(&[info]), None, "additional information {info}");
    }
    assert_eq!(head(&[0x19, 0x01]), None, "a cut argument");
}
