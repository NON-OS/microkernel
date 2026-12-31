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

//! The listings whose run gets a keep role beside it
//! (src/userspace/capsule_linux/keep_rule.rs): the SimpleX core alone.

use super::family::package_arg;
use super::keep_rule::{keeps, KEEPING};

#[test]
fn only_the_simplex_core_keeps_a_home() {
    // What init is given for a listing: the name behind `linux.`, by family.
    let run_keeps = |tail: &str| keeps(&package_arg(tail).unwrap());
    assert!(run_keeps("kali.nonos-simplex-core"));
    assert!(!run_keeps("kali.nonos-simplex-chat"), "the Terminal client keeps nothing");
    assert!(!run_keeps("kali.nonos-simplex-core.x"));
    assert!(!run_keeps("nonos-simplex-core"), "an Alpine package of that name is another");
    assert!(!run_keeps("blackarch.nonos-simplex-core"));
    assert!(!keeps(""));
    assert_eq!(KEEPING.len(), 1);
}
