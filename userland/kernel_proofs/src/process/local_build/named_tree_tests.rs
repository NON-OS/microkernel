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

//! The pack of a named start is the pack of the tree of the caller
//! (adr/0006-clang-lld-image-bound-go-run.md, C1): a name another tree
//! carries is ENOENT, as a name no pack carries, never found elsewhere.
//! Each refusal is its Linux errno.

use super::named_fixture::{admitted, packs, tree, word};
use crate::security::local_build::named_pack::image_in;
use crate::security::local_build::named_rule::{decide, Refusal, GRANTED_ROUTE};
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NOENT, ERRNO_PERM};

#[test]
fn cc_test_and_rustc_test_asking_compile_are_not_found() {
    let packs = packs();
    for name in ["compile", "asm", "link"] {
        let cc = decide(
            GRANTED_ROUTE,
            &admitted("cc-test"),
            word(name.as_bytes()),
            name.as_bytes(),
            &packs,
        );
        assert_eq!(cc, Err(Refusal::NoEnt), "cc-test asking {name}");
        let rustc = decide(
            GRANTED_ROUTE,
            &admitted("rustc-test"),
            word(name.as_bytes()),
            name.as_bytes(),
            &packs,
        );
        assert_eq!(rustc, Err(Refusal::NoEnt), "rustc-test asking {name}");
    }
    assert_eq!(
        decide(GRANTED_ROUTE, &admitted("go-test"), word(b"lld"), b"lld", &packs),
        Err(Refusal::NoEnt)
    );
}

#[test]
fn the_lookup_reads_the_pack_of_the_tree_alone() {
    let packs = packs();
    assert_eq!(image_in(&packs, tree("go-test"), b"compile").map(|i| i.name), Some("compile"));
    assert_eq!(image_in(&packs, tree("cc-test"), b"lld").map(|i| i.name), Some("lld"));
    assert_eq!(image_in(&packs, tree("cc-test"), b"compile"), None);
    assert_eq!(image_in(&packs, tree("rustc-test"), b"lld"), None);
    assert_eq!(image_in(&packs[1..], tree("go-test"), b"compile"), None, "go-test has no pack");
}

#[test]
fn a_name_is_matched_whole() {
    let packs = packs();
    let go = admitted("go-test");
    for name in [&b"compile\0"[..], b"compile.elf", b"pkg/tool/compile", b"Compile", b"comp"] {
        assert_eq!(
            decide(GRANTED_ROUTE, &go, word(name), name, &packs),
            Err(Refusal::NoEnt),
            "{name:?}"
        );
    }
}

#[test]
fn each_refusal_is_its_linux_errno() {
    assert_eq!(Refusal::Perm as i64, ERRNO_PERM);
    assert_eq!(Refusal::NoEnt as i64, ERRNO_NOENT);
    assert_eq!(Refusal::Inval as i64, ERRNO_INVAL);
}
