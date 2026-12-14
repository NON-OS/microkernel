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

//! The pack of go-test (ADR 0006, conditions C1 and C7 of the go run page):
//! the compile, asm and link images of nonos/amd64 that build-tools.sh
//! writes (userland/capsule_go_test/Capsule.mk), carried in the kernel so a
//! child that writes the tree of a run cannot change what the next start of
//! the compiler runs. Compiled on a development kernel built with go-test
//! alone (mod.rs); a tool image built in empty does not compile.

use super::named_pack::{Image, Pack};
use super::tool_trees::{ToolTree, TOOL_TREES};

/// The tree of go-test, the third of `TOOL_TREES`.
const GO: &ToolTree = &TOOL_TREES[2];

const IMAGES: [Image; 3] = [
    Image {
        name: "compile",
        bytes: include_bytes!("../../../target/upstream-go-test/pack/compile.elf"),
    },
    Image { name: "asm", bytes: include_bytes!("../../../target/upstream-go-test/pack/asm.elf") },
    Image { name: "link", bytes: include_bytes!("../../../target/upstream-go-test/pack/link.elf") },
];

/// The pack only a caller of the tree of go-test finds a name in.
pub(super) const PACK: Pack = Pack { tree: GO, images: &IMAGES };

/// Whether `a` and `b` are the same bytes, in a const context.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The pack is keyed by the tree of go-test and no other, and holds no
/// empty image: a build where either fails does not compile.
const _: () = {
    assert!(same(GO.service, "tool.go-test"), "the pack of go-test is keyed by another tree");
    let mut i = 0;
    while i < IMAGES.len() {
        assert!(!IMAGES[i].bytes.is_empty(), "a go-test tool image built in empty");
        i += 1;
    }
};
