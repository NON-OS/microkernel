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

//! A part that breaks a rule of the format refuses the bundle naming it
//! whole: a wrong root, a file meeting a file, a part not listed, a part
//! naming a part. The part still serves on its own, after its own check.

use super::fixture::{dir, file, part, shelved, store_over};
use super::parts_tests::{llvm, rust};
use crate::store::StoreError;

#[test]
fn a_part_that_breaks_a_rule_refuses_the_bundle_and_serves_alone() {
    let llvm = llvm();
    let wrong = rust([9; 32]);
    let meets = shelved("rust", &[dir("bin"), file("bin/clang", b"x"), part("llvm", llvm.root)]);
    let unlisted = rust(llvm.root);
    let inner = shelved("inner", &[file("i", b"i")]);
    let nested = shelved("llvm", &[file("x", b"x"), part("inner", inner.root)]);
    let over_nested = rust(nested.root);
    for (shelf, why, part_path) in [
        (vec![wrong, llvm.clone()], "a wrong root", Some("/toolchains/llvm/bin/clang")),
        (vec![meets, llvm.clone()], "a file meeting a file", Some("/toolchains/llvm/bin/clang")),
        (vec![unlisted], "a part not listed", None),
        (vec![over_nested, nested, inner], "a part naming a part", Some("/toolchains/llvm/x")),
    ] {
        let s = store_over(shelf);
        assert_eq!(s.stat("/toolchains/rust/bin/rustc").err(), Some(StoreError::Io), "{why}");
        assert_eq!(s.stat("/toolchains/rust").err(), Some(StoreError::Io), "{why}: held");
        if let Some(path) = part_path {
            assert!(s.stat(path).is_ok(), "{why}: the part serves alone");
        }
    }
}

#[test]
fn a_part_mounted_for_another_bundle_still_checks_its_own_parts() {
    let inner = shelved("inner", &[file("i", b"i")]);
    let nested = shelved("llvm", &[file("x", b"x"), part("inner", [7; 32])]);
    let s = store_over(vec![rust(nested.root), nested, inner]);
    assert_eq!(s.stat("/toolchains/rust").err(), Some(StoreError::Io));
    assert_eq!(
        s.stat("/toolchains/llvm/x").err(),
        Some(StoreError::Io),
        "its part has a wrong root"
    );
}
