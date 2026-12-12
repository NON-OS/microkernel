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

//! A set of files as bytes: one encoding a set, and no path a set holds
//! leaves the folder it is unpacked in.

use nonos_nox_work::files::{pack, unpack, MAGIC, MAX_FILES, MAX_PATH};

#[test]
fn a_set_unpacks_to_what_was_packed() {
    let set: [(&str, &[u8]); 3] = [("a.py", b"x"), ("tests/sealed/test_a.py", b""), ("z", b"zz")];
    let bytes = pack(&set).unwrap();
    let back = unpack(&bytes).unwrap();
    assert_eq!(back.len(), 3);
    for ((p, d), (q, e)) in set.iter().zip(&back) {
        assert_eq!((*p, *d), (q.as_str(), e.as_slice()));
    }
    let empty = pack(&[]).unwrap();
    assert_eq!(empty, [MAGIC, &[0; 4]].concat());
    assert_eq!(unpack(&empty).unwrap().len(), 0);
}

#[test]
fn a_path_outside_the_folder_is_no_set() {
    let long = "a".repeat(MAX_PATH + 1);
    for p in ["", "/etc/x", "../x", "a/../../x", "a/./b", "a//b", "a/", "a\\b", "a\0b", &long] {
        assert_eq!(pack(&[(p, b"x")]), None, "{p:?}");
        let mut bytes = pack(&[(&"q".repeat(p.len().clamp(1, MAX_PATH)), b"x")]).unwrap();
        if !p.is_empty() && p.len() <= MAX_PATH {
            bytes[MAGIC.len() + 6..][..p.len()].copy_from_slice(p.as_bytes());
            assert_eq!(unpack(&bytes), None, "{p:?}");
        }
    }
    assert!(pack(&[(&"a".repeat(MAX_PATH), b"x")]).is_some());
}

#[test]
fn a_set_has_one_encoding() {
    assert_eq!(pack(&[("b", b"1"), ("a", b"2")]), None, "not ascending");
    assert_eq!(pack(&[("a", b"1"), ("a", b"2")]), None, "twice");
    let bytes = pack(&[("a", b"1"), ("b", b"2")]).unwrap();
    let mut swapped = bytes.clone();
    swapped[MAGIC.len() + 6] = b'b';
    swapped[MAGIC.len() + 6 + 1 + 4 + 1 + 2] = b'a';
    assert_eq!(unpack(&swapped), None, "not ascending");
    assert_eq!(unpack(&[&bytes[..], &[0]].concat()), None, "a byte after");
    assert_eq!(unpack(&bytes[..bytes.len() - 1]), None, "short");
    let mut more = bytes.clone();
    more[MAGIC.len() + 3] = 3;
    assert_eq!(unpack(&more), None, "a count past the end");
    let mut magic = bytes.clone();
    magic[0] ^= 1;
    assert_eq!(unpack(&magic), None, "magic");
    let names: Vec<String> = (0..=MAX_FILES).map(|i| format!("{i:05}")).collect();
    let many: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b""[..])).collect();
    assert_eq!(pack(&many), None, "too many files");
    assert!(pack(&many[..MAX_FILES]).is_some());
    let mut big = MAGIC.to_vec();
    big.extend_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(unpack(&big), None, "too many files");
}
