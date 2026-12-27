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

//! The box a toolchain's chain of programs runs in. Each listing of
//! nonos-data/market/images binds its one program to its box; every other
//! program of the image (cargo, make, cc1, as, ld, the go tools) has no policy
//! beside it and no vendor row, so `choose` gives it the unlisted policy,
//! and each exec runs inside both boxes (identity_exec.rs). The unlisted mask
//! is the toolchain box itself, so cargo starting rustc and rustc starting
//! the linker keep FILES_HOME, EXEC and TTY; JIT, which the Node box adds,
//! is not kept through a program with no policy, such as npm's script.

use crate::app::choose::choose;
use crate::app::identity::AppIdentity;
use nonos_linux_policy::mask::{EXEC, FILES_HOME, JIT, TTY};
use nonos_linux_policy::{unlisted, LinuxAppPolicy, UNLISTED_MASK};

const IMAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/market/images");
const BOX: u64 = FILES_HOME | EXEC | TTY;

/// The `mask_bits` of the box of listing `name`, read from its entry.
fn listed_mask(name: &str) -> u64 {
    let path = format!("{IMAGES}/linux.nonos-image-{name}.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let at =
        text.find("\"mask_bits\": \"0x").unwrap_or_else(|| panic!("{path}: no mask_bits")) + 16;
    let end = at + text[at..].find('"').unwrap();
    u64::from_str_radix(&text[at..end], 16).unwrap()
}

/// The identity of the listing's own program, bound to its box.
fn listed(name: &str, program: u8) -> AppIdentity {
    AppIdentity::of(LinuxAppPolicy { mask: listed_mask(name), ..unlisted([program; 32]) })
}

/// The identity of a program the image carries with no policy of its own.
fn beside(program: u8) -> AppIdentity {
    AppIdentity::of(choose(&[program; 32], &[], None).unwrap())
}

#[test]
fn every_toolchain_box_is_the_unlisted_box_but_node_which_adds_jit() {
    for name in ["gcc", "clang17", "go", "rust", "python3"] {
        assert_eq!(listed_mask(name), BOX, "{name}");
    }
    assert_eq!(listed_mask("nodejs"), BOX | JIT);
    assert_eq!(UNLISTED_MASK, BOX);
}

#[test]
fn cargo_starting_rustc_starting_the_linker_keeps_the_box() {
    let cargo = beside(1);
    let rustc = cargo.exec(&listed("rust", 2));
    let cc = rustc.exec(&beside(3));
    let ld = cc.exec(&beside(4));
    for (what, g) in [("cargo", &cargo), ("rustc", &rustc), ("cc", &cc), ("ld", &ld)] {
        assert_eq!(g.mask, BOX, "{what}");
    }
    // A build script cargo built and starts runs in the same box.
    assert_eq!(cargo.exec(&beside(5)).mask, BOX);
}

#[test]
fn make_starting_gcc_and_its_tools_keeps_the_box() {
    let make = beside(1);
    let gcc = make.exec(&listed("gcc", 2));
    let chain = [beside(3), beside(4), beside(5)].iter().fold(gcc, |g, p| g.exec(p));
    assert_eq!(gcc.mask, BOX);
    assert_eq!(chain.mask, BOX);
}

#[test]
fn go_starting_compile_asm_and_link_keeps_the_box() {
    let go = listed("go", 1);
    for tool in [2, 3, 4, 5] {
        assert_eq!(go.exec(&beside(tool)).mask, BOX);
    }
}

#[test]
fn node_typed_keeps_jit_and_node_under_a_script_with_no_policy_does_not() {
    let node = listed("nodejs", 1);
    assert_eq!(node.mask, BOX | JIT);
    // npm is a script: its identity is its own, with no policy, so the node
    // it runs is held inside the unlisted box and loses JIT.
    let npm = beside(2);
    assert_eq!(npm.exec(&node).mask, BOX);
}
