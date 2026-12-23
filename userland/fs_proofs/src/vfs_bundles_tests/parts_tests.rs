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

//! A bundle mounted with its parts, merged by meet: rustc and LLVM, each
//! with `bin`, `lib` and `include`, served as one tree, each directory
//! once; a part entry never a node; a part shared by two bundles read
//! once.

use nonos_libc::toolchain::toolchain_reads;

use super::fixture::{dir, file, names, open_read, part, program, shelved, store_over, OWNER};
use crate::store::StoreError;

pub(super) fn llvm() -> nonos_libc::toolchain::Shelved {
    let items = [
        dir("bin"),
        program("bin/clang", b"clang"),
        program("bin/lld", b"lld"),
        dir("include"),
        dir("include/llvm"),
        file("include/llvm/IR.h", b"#pragma once\n"),
        dir("lib"),
        file("lib/libLLVM.so", b"llvm"),
    ];
    shelved("llvm", &items)
}

pub(super) fn rust(llvm_root: [u8; 32]) -> nonos_libc::toolchain::Shelved {
    let items = [
        dir("bin"),
        program("bin/rustc", b"rustc"),
        dir("include"),
        file("include/rust.h", b"rust"),
        dir("lib"),
        dir("lib/rustlib"),
        file("lib/librustc_driver.so", b"driver"),
        part("llvm", llvm_root),
    ];
    shelved("rust", &items)
}

#[test]
fn rustc_and_llvm_trees_merge_into_one() {
    let llvm = llvm();
    let mut s = store_over(vec![rust(llvm.root), llvm]);
    let bin = names(&s.children("/toolchains/rust/bin", 4096, 1, None, false));
    assert_eq!(
        bin,
        ["/toolchains/rust/bin/clang", "/toolchains/rust/bin/lld", "/toolchains/rust/bin/rustc"]
    );
    let root = names(&s.children("/toolchains/rust", 4096, 1, None, false));
    assert_eq!(
        root,
        ["/toolchains/rust/bin/", "/toolchains/rust/include/", "/toolchains/rust/lib/"]
    );
    let all = names(&s.list("/toolchains/rust", 4096, 1, false));
    assert_eq!(all.iter().filter(|n| *n == "/toolchains/rust/lib/").count(), 1, "{all:?}");
    assert!(all.contains(&"/toolchains/rust/include/llvm/IR.h".to_string()));
    assert!(!all.iter().any(|n| n.ends_with("/llvm/") && n.matches('/').count() == 4));
    let fd = open_read(&mut s, "/toolchains/rust/bin/clang").expect("a file of the part");
    assert_eq!(s.read(fd, OWNER, 16).unwrap(), b"clang");
    assert_eq!(s.stat("/toolchains/rust/bin/clang").unwrap(), (5, false, 0, 0o755));
    assert_eq!(s.stat("/toolchains/rust/llvm").err(), Some(StoreError::NotFound), "no node");
    assert!(s.stat("/toolchains/llvm/bin/clang").is_ok(), "and on its own");
}

#[test]
fn a_part_shared_by_two_bundles_is_read_once() {
    let llvm = llvm();
    let swift = shelved("swift", &[file("swiftc", b"swiftc"), part("llvm", llvm.root)]);
    let s = store_over(vec![rust(llvm.root), swift, llvm]);
    assert!(s.stat("/toolchains/rust/bin/clang").is_ok());
    let asked = toolchain_reads();
    assert!(s.stat("/toolchains/swift/bin/clang").is_ok());
    assert_eq!(toolchain_reads(), asked + 2, "its own header and table alone");
}

#[test]
fn a_part_entry_named_as_a_directory_of_the_part_is_no_node() {
    let bin = shelved("bin", &[dir("bin"), program("bin/tool", b"tool")]);
    let kit = shelved("kit", &[file("readme", b"r"), part("bin", bin.root)]);
    let s = store_over(vec![kit, bin]);
    let root = names(&s.children("/toolchains/kit", 4096, 1, None, false));
    assert_eq!(root, ["/toolchains/kit/bin/", "/toolchains/kit/readme"]);
    assert_eq!(s.stat("/toolchains/kit/bin").unwrap().1, true);
    assert!(s.stat("/toolchains/kit/bin/tool").is_ok());
}
