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

//! `mem:<MiB>`, an `allow:` item naming the box's memory ceiling
//! (boxed/items.rs): taken from 1 MiB to MOST_MIB, never past the memory
//! the personality tells a guest the machine has, hashed only when named.

use crate::boxed::hash::box_hash;
use crate::boxed::memory::{ceiling_of, MOST_MIB, STRICT};
use crate::boxed::preset::parse;

const MIB: u64 = 1 << 20;

#[test]
fn a_named_ceiling_is_the_run_s() {
    let p = parse(b"allow:/tmp/out,mem:256").unwrap();
    assert_eq!(p.memory, Some(256 * MIB));
    assert_eq!(ceiling_of(p.memory, p.preset), Some(256 * MIB));
    let most = parse(format!("allow:/tmp/out,mem:{MOST_MIB}").as_bytes()).unwrap();
    assert_eq!(most.memory, Some(MOST_MIB * MIB));
    // None named: the preset's own, strict's alone.
    let strict = parse(b"strict").unwrap();
    assert_eq!((strict.memory, ceiling_of(strict.memory, strict.preset)), (None, Some(STRICT)));
    let open = parse(b"allow:/tmp/out").unwrap();
    assert_eq!(ceiling_of(open.memory, open.preset), None);
}

#[test]
fn a_ceiling_past_the_machine_or_not_a_number_is_refused() {
    for word in [
        "allow:/tmp/out,mem:0",
        "allow:/tmp/out,mem:2048",
        "allow:/tmp/out,mem:99999",
        "allow:/tmp/out,mem:",
        "allow:/tmp/out,mem:1g",
        "allow:/tmp/out,mem:-5",
        "allow:/tmp/out,mem:+5",
        "allow:/tmp/out,mem:256,mem:256",
    ] {
        assert!(parse(word.as_bytes()).is_err(), "{word}");
    }
}

#[test]
fn the_most_is_under_the_memory_a_guest_is_told() {
    let sizes = include_str!("../../../../capsule_linux/src/linux/file/system/declared/sizes.rs");
    let line = sizes.lines().find(|l| l.starts_with("pub const MEMORY: u64 = ")).unwrap();
    let hex = line.trim_start_matches("pub const MEMORY: u64 = 0x").trim_end_matches(';');
    let memory = u64::from_str_radix(&hex.replace('_', ""), 16).unwrap();
    assert!(MOST_MIB * MIB <= memory && (MOST_MIB + 1) * MIB > memory);
}

#[test]
fn a_ceiling_is_hashed_only_when_named() {
    let plain = box_hash(&parse(b"allow:/tmp/out").unwrap());
    let named = box_hash(&parse(b"allow:/tmp/out,mem:256").unwrap());
    let other = box_hash(&parse(b"allow:/tmp/out,mem:257").unwrap());
    assert_ne!(plain, named);
    assert_ne!(named, other);
    assert_eq!(
        named,
        box_hash(&parse(b"allow:mem:256,/tmp/out").unwrap()),
        "its place in the word"
    );
}
