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

//! The guards the review of the mount asked for: a part found mounted with
//! parts of its own refuses the bundle naming it, whichever was looked up
//! first; a retry after a part got no answer reads only the part; a
//! refused bundle leaves the listing; each way out of handles has its own
//! errno.

use nonos_libc::drive::set_time_ms;
use nonos_libc::toolchain::{fail_reads_of, refuse_toolchain, toolchain_reads, Shelved};

use super::fixture::{bytes, file, go_bundle, names, open_read, part, shelved, store_over, OWNER};
use crate::protocol::{EMFILE, ENFILE};
use crate::store::{OpenMode, StoreError};
use crate::vfs_util::map_store_err;

#[test]
fn a_part_mounted_with_parts_first_still_refuses_the_bundle_naming_it() {
    let c = shelved("c", &[file("c", b"c")]);
    let b = shelved("b", &[file("b", b"b"), part("c", c.root)]);
    let a = shelved("a", &[file("a", b"a"), part("b", b.root)]);
    let s = store_over(vec![a, b, c]);
    assert!(s.stat("/toolchains/b/c").is_ok(), "b mounts with its part first");
    assert_eq!(s.stat("/toolchains/a/a").err(), Some(StoreError::Io), "a names b, which names c");
    assert!(s.stat("/toolchains/b/b").is_ok(), "b serves on");
}

fn rust_over_llvm() -> Vec<Shelved> {
    let llvm = shelved("llvm", &[file("clang", b"clang")]);
    vec![shelved("rust", &[file("rustc", b"rustc"), part("llvm", llvm.root)]), llvm]
}

#[test]
fn a_retry_after_a_part_got_no_answer_reads_only_the_part() {
    set_time_ms(50_000);
    let s = store_over(rust_over_llvm());
    s.stat("/toolchains").expect("listed");
    fail_reads_of(1, -5, 1);
    assert_eq!(s.stat("/toolchains/rust/rustc").err(), Some(StoreError::Io));
    set_time_ms(51_000);
    let asked = toolchain_reads();
    assert!(s.stat("/toolchains/rust/rustc").is_ok());
    assert_eq!(toolchain_reads() - asked, 2, "the header and table of llvm, none of rust");
    assert!(s.stat("/toolchains/rust/clang").is_ok());
}

#[test]
fn a_bundle_waiting_on_its_part_is_never_served_and_can_be_refused() {
    set_time_ms(60_000);
    let s = store_over(rust_over_llvm());
    s.stat("/toolchains").expect("listed");
    fail_reads_of(1, -5, 1);
    assert_eq!(s.stat("/toolchains/rust/rustc").err(), Some(StoreError::Io));
    assert_eq!(s.stat("/toolchains/rust/rustc").err(), Some(StoreError::WouldBlock));
    assert!(s.children("/toolchains/rust", 4096, 1, None, false).is_empty());
    refuse_toolchain(1);
    set_time_ms(61_000);
    assert_eq!(s.stat("/toolchains/rust/rustc").err(), Some(StoreError::Io));
    assert_eq!(names(&s.children("/toolchains", 4096, 1, None, false)), Vec::<String>::new());
}

#[test]
fn a_refused_bundle_leaves_the_listing_of_the_top() {
    let lua = shelved("lua", &[file("lua", b"elf")]);
    let s = store_over(vec![go_bundle(&bytes(10)), lua]);
    refuse_toolchain(0);
    assert_eq!(s.stat("/toolchains/go").err(), Some(StoreError::Io));
    assert_eq!(names(&s.children("/toolchains", 4096, 1, None, false)), ["/toolchains/lua/"]);
    assert_eq!(names(&s.list("/toolchains", 4096, 1, false)), ["/toolchains/lua/"]);
}

#[test]
fn one_process_out_of_handles_is_emfile_and_all_out_is_enfile() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let path = "/toolchains/go/bin/go";
    for owner in 0..16u32 {
        for _ in 0..64 {
            s.open(path, 100 + owner, OpenMode::READ).expect("open");
        }
    }
    let one = s.open(path, 100, OpenMode::READ).err();
    assert_eq!(one.map(map_store_err), Some(EMFILE));
    assert_eq!(open_read(&mut s, path).err().map(map_store_err), Some(ENFILE));
    assert_eq!(s.close_ended(|pid| pid == OWNER), 1024);
    assert!(open_read(&mut s, path).is_ok());
}
