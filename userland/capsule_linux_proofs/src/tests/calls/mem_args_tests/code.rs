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

//! No result of a call is written into code: the rule, by the byte, and its
//! place before the first copy.

use crate::linux::guest::mem_code::meets_code;
use crate::linux::guest::{Region, PAGE};

const AT: u64 = 0x40_0000;

fn regions() -> [Region; 3] {
    let r = Region { len: PAGE, access: true, backed: true, ..Region::default() };
    [
        Region { at: AT, write: true, ..r },
        Region { at: AT + PAGE, exec: true, ..r },
        Region { at: AT + 2 * PAGE, ..r },
    ]
}

#[test]
fn a_write_that_meets_code_by_one_byte_is_seen() {
    let r = regions();
    assert!(!meets_code(&r, AT, PAGE), "all of the page before it");
    assert!(meets_code(&r, AT, PAGE + 1), "its first byte");
    assert!(meets_code(&r, AT + 2 * PAGE - 1, 1), "its last byte");
    assert!(!meets_code(&r, AT + 2 * PAGE, 8), "the page after it");
    assert!(meets_code(&r, AT, 3 * PAGE), "all of it, from outside");
    assert!(!meets_code(&r, AT + PAGE, 0), "nothing is written");
    assert!(meets_code(&r, AT, u64::MAX), "a length that would wrap");
}

const COPY: &str = include_str!("../../../../../capsule_linux/src/linux/guest/mem_copy.rs");
const SEGMENT: &str = include_str!("../../../../../capsule_linux/src/linux/image/segment.rs");

#[test]
fn every_result_is_asked_before_a_byte_moves() {
    let write = &COPY[COPY.find("pub fn write(").unwrap()..COPY.find("pub fn fill(").unwrap()];
    let asked = write.find("if meets_code(&self.regions, addr, bytes.len() as u64)").unwrap();
    assert!(asked < write.find("self.fill(addr, bytes)").unwrap());
    assert_eq!(COPY.matches("mk_peer_write(").count(), 1, "one way in");
    assert!(SEGMENT.contains("guest.fill(at, body)"), "a proved image lays its code down");
}
