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

//! The words of an enrol ask (ask/enrol_words.rs): every cap a release root
//! may hold is named, none is left out, and the longest line fits the strip.

use super::enrol_words::{cap_names, longest, NAMED, NONE, WORDS};
use super::rule::caps::{CORE_EXEC, IPC, MEMORY};

const FILE_SYSTEM: u64 = 1 << 6;

#[test]
fn the_named_caps_are_the_local_ceiling_and_nothing_more() {
    let union = NAMED.iter().fold(0, |acc, (bit, _)| acc | bit);
    assert_eq!(union, CORE_EXEC | IPC | MEMORY | FILE_SYSTEM);
    let names: Vec<&[u8]> = NAMED.iter().map(|(_, n)| *n).collect();
    assert_eq!(names, [&b"CoreExec"[..], b"IPC", b"Memory", b"FileSystem"]);
}

#[test]
fn every_set_of_named_caps_shows_each_cap_once_lowest_first() {
    for set in 0u64..16 {
        let caps: u64 = (0..4).filter(|i| set >> i & 1 == 1).map(|i| NAMED[i].0).sum();
        let (names, n) = cap_names(caps).unwrap();
        let want: Vec<&[u8]> = (0..4).filter(|i| set >> i & 1 == 1).map(|i| NAMED[i].1).collect();
        assert_eq!(&names[..n], &want[..], "caps {caps:#x}");
    }
    assert_eq!(cap_names(0).map(|(_, n)| n), Some(0));
    assert_eq!(NONE, b"none");
}

#[test]
fn a_cap_without_a_name_shows_no_line_rather_than_fewer_caps() {
    let union = NAMED.iter().fold(0, |acc, (bit, _)| acc | bit);
    for bit in (0..64).map(|b| 1u64 << b).filter(|b| b & union == 0) {
        assert!(cap_names(bit).is_none(), "bit {bit:#x} named");
        assert!(cap_names(union | bit).is_none(), "bit {bit:#x} dropped");
    }
}

#[test]
fn the_line_is_worded_as_asked_and_the_longest_fits_the_strip() {
    assert_eq!(
        WORDS,
        [&b"Install \""[..], b"\" release ", b" from another machine, caps ", b", root "]
    );
    let line = b"Install \"\" release 18446744073709551615 from another machine, caps \
        CoreExec, IPC, Memory, FileSystem, root 0x0123456789abcdef";
    assert_eq!(longest(0), line.len());
    assert_eq!(longest(32), 157);
    let strip = include_str!("../../../../src/security/workbench/strip_line.rs");
    assert!(strip.contains("pub(crate) const LINE_MAX: usize = 160;"));
}
