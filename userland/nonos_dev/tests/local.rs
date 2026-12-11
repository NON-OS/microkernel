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

//! The local tag: what it binds, the phrases that keep a manifest from one,
//! and the ceiling held to the kernel.

use nonos_dev::{beyond_local, local_tag, parse, tag_bits, LOCAL_CEILING, WORDS};

/// The kernel file that sets the ceiling the tag is minted under.
const KERNEL_RULES: &str = include_str!("../../../src/security/local_build/rules_admit.rs");

#[test]
fn the_ceiling_is_the_kernels() {
    let bit = |name: &str| -> u64 {
        let at = KERNEL_RULES.find(&format!("pub const {name}: u64 = 1 << ")).expect(name);
        let rest = &KERNEL_RULES[at..];
        let n = &rest[rest.find("<< ").unwrap() + 3..rest.find(';').unwrap()];
        1u64 << n.parse::<u32>().unwrap()
    };
    let line = KERNEL_RULES.lines().find(|l| l.starts_with("pub const LOCAL_CEILING")).unwrap();
    let rhs = &line[line.find('=').unwrap() + 1..line.find(';').unwrap()];
    let kernel = rhs.split('|').map(|n| bit(n.trim())).fold(0, |a, b| a | b);
    assert_eq!(LOCAL_CEILING, kernel);
}

#[test]
fn a_manifest_inside_the_ceiling_is_tagged_for_all_it_may_hold() {
    let m =
        parse(b"name: notes\nlanguage: c\nneeds: run\nmay ask for: keep its own files\n").unwrap();
    assert_eq!(local_tag(&m), Ok(0x11 | 0x40));
    assert_eq!(tag_bits(&m), m.required | m.optional);
}

#[test]
fn what_reaches_past_the_ceiling_is_named_in_the_manifests_words() {
    let text = "name: chat\nlanguage: go\nneeds: run, use the network\n\
                may ask for: show a window, keep its own files\n";
    let m = parse(text.as_bytes()).unwrap();
    assert_eq!(beyond_local(&m), ["use the network", "show a window"]);
    assert_eq!(local_tag(&m), Err(vec!["use the network", "show a window"]));
}

#[test]
fn each_phrase_is_inside_or_wholly_outside() {
    for (w, bits) in WORDS {
        let inside = bits & LOCAL_CEILING;
        assert!(inside == 0 || inside == *bits, "{w} straddles the ceiling");
    }
}
