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

//! What vfs holds and how it asks again: a list the kernel has not given
//! yet, a list it refuses, a mount whose read failed, asked at most once a
//! second; a table past the budget or naming another bundle, refused; the
//! handles of one process bounded and closed when it ends.

use nonos_libc::drive::set_time_ms;
use nonos_libc::toolchain::{fail_next_list, fail_reads, Shelved, LIST_EIO, LIST_EPERM};
use nonos_toolchain_bundle::TABLE_BUDGET;

use super::fixture::{bytes, file, go_bundle, open_read, shelved, store_over, OWNER};
use crate::store::{OpenMode, StoreError};

const EAGAIN: i64 = -11;

#[test]
fn a_list_not_given_yet_is_eagain_then_asked_again_a_second_later() {
    set_time_ms(10_000);
    let s = store_over(vec![go_bundle(&bytes(10))]);
    fail_next_list(LIST_EIO);
    assert_eq!(s.stat("/toolchains/go").err(), Some(StoreError::WouldBlock));
    assert_eq!(s.stat("/toolchains/go").err(), Some(StoreError::WouldBlock), "within the second");
    set_time_ms(11_000);
    assert!(s.stat("/toolchains/go").unwrap().1);
}

#[test]
fn a_vfs_with_no_mark_serves_no_toolchain() {
    let s = store_over(vec![go_bundle(&bytes(10))]);
    fail_next_list(LIST_EPERM);
    assert_eq!(s.stat("/toolchains").err(), Some(StoreError::NotFound));
    assert_eq!(s.stat("/toolchains/go").err(), Some(StoreError::NotFound), "held, not asked again");
}

#[test]
fn a_list_naming_a_bundle_twice_serves_none() {
    let s = store_over(vec![go_bundle(&bytes(10)), go_bundle(&bytes(20))]);
    assert_eq!(s.stat("/toolchains/go").err(), Some(StoreError::NotFound));
}

#[test]
fn a_mount_whose_read_failed_waits_a_second_and_is_not_held() {
    set_time_ms(20_000);
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    fail_reads(-5, 1);
    assert_eq!(open_read(&mut s, "/toolchains/go/bin/go").err(), Some(StoreError::Io));
    assert_eq!(open_read(&mut s, "/toolchains/go/bin/go").err(), Some(StoreError::WouldBlock));
    set_time_ms(21_000);
    assert!(open_read(&mut s, "/toolchains/go/bin/go").is_ok());
}

#[test]
fn a_kernel_busy_with_the_hashes_is_eagain() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let fd = open_read(&mut s, "/toolchains/go/bin/go").expect("open");
    fail_reads(EAGAIN, 2);
    assert_eq!(s.read_at(fd, OWNER, 0, 4).unwrap(), b"\x7fELF", "the third try is served");
    fail_reads(EAGAIN, 3);
    assert_eq!(s.read(fd, OWNER, 4).err(), Some(StoreError::WouldBlock));
    assert_eq!(s.read(fd, OWNER, 4).unwrap(), b"\x7fELF", "nothing held, the position kept");
}

#[test]
fn a_header_naming_another_bundle_is_refused() {
    let mut liar = go_bundle(&bytes(10));
    liar.name = [0; 32];
    liar.name[..4].copy_from_slice(b"rust");
    let s = store_over(vec![liar]);
    assert_eq!(s.stat("/toolchains/rust/bin/go").err(), Some(StoreError::Io));
}

#[test]
fn a_table_past_the_budget_is_refused_before_it_is_read() {
    let good = shelved("tiny", &[file("t", b"t")]);
    let mut body = good.body[..128].to_vec();
    body[12..16].copy_from_slice(&65_536u32.to_le_bytes());
    let need = 128 + 65_536 * 320;
    assert!(need as u64 > TABLE_BUDGET);
    body.resize(need + 4096, 0);
    let fat = Shelved { name: good.name, root: good.root, body, refused: false };
    let s = store_over(vec![fat]);
    let asked = nonos_libc::toolchain::toolchain_reads();
    assert_eq!(s.stat("/toolchains/tiny/t").err(), Some(StoreError::Io));
    assert_eq!(nonos_libc::toolchain::toolchain_reads(), asked + 1, "the header alone");
}

#[test]
fn one_process_holds_at_most_64_handles_and_its_end_closes_them() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let fds: Vec<u32> =
        (0..64).map(|_| open_read(&mut s, "/toolchains/go/bin/go").unwrap()).collect();
    assert_eq!(open_read(&mut s, "/toolchains/go/bin/go").err(), Some(StoreError::OwnerHandles));
    assert!(s.open("/toolchains/go/bin/go", OWNER + 1, OpenMode::READ).is_ok(), "another one");
    assert_eq!(s.close_ended(|pid| pid != OWNER), 64);
    assert_eq!(s.read(fds[0], OWNER, 1).err(), Some(StoreError::BadFd));
    assert!(open_read(&mut s, "/toolchains/go/bin/go").is_ok());
}
