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

//! The packs of the named start (src/security/local_build/named_pack.rs):
//! every name fits the form word, a tree has one pack and a pack names an
//! image once; a pack the lookup could read two ways finds nothing, so a
//! second pack of a tree never hides behind the first.

use super::named_fixture::{packs, tree};
use crate::security::local_build::named_pack::{image_in, sound, Image, Pack, PACKS};
use crate::security::local_build::named_word::NAME_MAX;

const COMPILE: [Image; 1] = [Image { name: "compile", bytes: b"\x7fELF compile" }];
const OTHER: [Image; 1] = [Image { name: "compile", bytes: b"\x7fELF other" }];
const TWICE: [Image; 2] = [
    Image { name: "compile", bytes: b"\x7fELF compile" },
    Image { name: "compile", bytes: b"\x7fELF other" },
];

#[test]
fn the_packs_of_the_kernel_and_of_the_tests_are_sound() {
    assert!(sound(PACKS) && sound(&packs()));
    assert!(sound(&[]), "no pack at all");
}

#[test]
fn a_name_past_the_word_or_no_name_is_unsound() {
    let long = Box::leak(String::from("a").repeat(NAME_MAX as usize + 1).into_boxed_str());
    let most = Box::leak(String::from("a").repeat(NAME_MAX as usize).into_boxed_str());
    let go = tree("go-test");
    for (name, ok) in [("", false), (&*long, false), (&*most, true), ("a", true)] {
        let images: &'static [Image] = Box::leak(Box::new([Image { name, bytes: b"" }]));
        assert_eq!(sound(&[Pack { tree: go, images }]), ok, "{}", name.len());
    }
}

#[test]
fn a_second_pack_of_a_tree_is_unsound_and_finds_nothing() {
    let (go, cc) = (tree("go-test"), tree("cc-test"));
    let two = [Pack { tree: go, images: &COMPILE }, Pack { tree: go, images: &OTHER }];
    assert!(!sound(&two));
    assert_eq!(image_in(&two, go, b"compile"), None, "neither pack is read");
    // One pack to each of two trees, with the same name, is sound.
    let apart = [Pack { tree: go, images: &COMPILE }, Pack { tree: cc, images: &OTHER }];
    assert!(sound(&apart));
    assert_eq!(image_in(&apart, go, b"compile").map(|i| i.bytes), Some(&b"\x7fELF compile"[..]));
    assert_eq!(image_in(&apart, cc, b"compile").map(|i| i.bytes), Some(&b"\x7fELF other"[..]));
}

#[test]
fn a_name_twice_in_a_pack_is_unsound_and_finds_nothing() {
    let go = tree("go-test");
    let twice = [Pack { tree: go, images: &TWICE }];
    assert!(!sound(&twice));
    assert_eq!(image_in(&twice, go, b"compile"), None);
    // Beside a sound pack of another tree it is still found by no caller.
    let beside =
        [Pack { tree: tree("cc-test"), images: &COMPILE }, Pack { tree: go, images: &TWICE }];
    assert!(!sound(&beside));
    assert_eq!(image_in(&beside, go, b"compile"), None);
}
