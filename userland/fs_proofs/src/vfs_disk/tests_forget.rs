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

//! OP_STORE_FORGET: the kept copy of a file taken off the disk at the word
//! of the program that created the file, on either kind of boot, wiped
//! with zeros where it lay, and the store loading whole at every cut.

use nonos_disk_map::STORE_BASE_LBA;
use nonos_libc::{disk, set_keeping};

use super::fixture::{bytes, image, install, Layout};
use super::run::{digests, every_cut, load};
use crate::files_fixture::{put, PID};
use crate::protocol::{decode_request, EACCES, HDR_LEN, OP_STORE_FORGET};
use crate::store::Store;
use crate::vfs_handlers::store_forget::store_forget;

/// Every sector of the store the fixtures can reach.
const SPAN: usize = 1 << 20;

/// The status of OP_STORE_FORGET of `path` as `pid` asks it.
fn forget(s: &mut Store, path: &str, pid: u32) -> i32 {
    let payload = [&pid.to_le_bytes()[..], &[path.len() as u8], path.as_bytes()].concat();
    let len = (payload.len() as u32).to_le_bytes();
    let head = [&0x4E4F_5646u32.to_le_bytes()[..], &[1, 0], &OP_STORE_FORGET.to_le_bytes()];
    let b = [&head.concat()[..], &[0; 8], &len, &payload].concat();
    let rx = store_forget(s, decode_request(&b).expect("a well formed frame"), pid);
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

/// A disk that kept `path` with `data` on an earlier boot, and a store in
/// which this boot's program `PID` made the file again.
fn kept_before(path: &str, data: &[u8]) -> Store {
    install(&image(&[(path, data)], Layout::Installer));
    made_again(path, data)
}

/// The store of a boot on which `PID` made `path` again.
fn made_again(path: &str, data: &[u8]) -> Store {
    let mut s = Store::new();
    for dir in ["/home", "/home/nonos"] {
        s.mkdir(dir, PID).expect("mkdir");
    }
    put(&mut s, path, data);
    s
}

fn names() -> Vec<String> {
    load().expect("the store loads").into_iter().map(|(n, _)| n).collect()
}

#[test]
fn the_owner_takes_its_kept_copy_off_the_disk_and_every_byte_of_it_is_zero() {
    set_keeping(true);
    let data = bytes(5, 150_000);
    let mut s = kept_before("/home/nonos/a.txt", &data);
    assert_eq!(names(), vec![String::from("/home/nonos/a.txt")]);
    assert_eq!(forget(&mut s, "/home/nonos/a.txt", PID), 0);
    assert_eq!(names(), Vec::<String>::new(), "a power off brings nothing back");
    let store = disk::get(STORE_BASE_LBA, SPAN);
    assert!(!store.windows(64).any(|w| w == &data[..64]), "none of its bytes stay on the disk");
    set_keeping(false);
}

#[test]
fn another_program_may_not_and_the_disk_is_left_as_it_was() {
    set_keeping(true);
    let mut s = kept_before("/home/nonos/a.txt", b"of the first program");
    let before = disk::get(STORE_BASE_LBA, SPAN);
    assert_eq!(forget(&mut s, "/home/nonos/a.txt", PID + 1), EACCES);
    assert_eq!(disk::get(STORE_BASE_LBA, SPAN), before);
    assert_eq!(names(), vec![String::from("/home/nonos/a.txt")]);
    set_keeping(false);
}

#[test]
fn a_boot_that_keeps_nothing_may_take_a_copy_off_writing_only_zeros() {
    set_keeping(false);
    let mut s = kept_before("/home/nonos/a.txt", b"kept on an installed boot");
    let before = disk::get(STORE_BASE_LBA, SPAN);
    assert_eq!(forget(&mut s, "/home/nonos/a.txt", PID), 0);
    let after = disk::get(STORE_BASE_LBA, SPAN);
    assert!(before.iter().zip(&after).all(|(b, a)| a == b || *a == 0), "only zeros");
    assert_eq!(names(), Vec::<String>::new());
}

#[test]
fn a_file_never_kept_is_no_change_and_a_read_only_tree_is_refused() {
    set_keeping(true);
    let mut s = kept_before("/home/nonos/a.txt", b"kept");
    put(&mut s, "/home/nonos/b.txt", b"never kept");
    let before = disk::get(STORE_BASE_LBA, SPAN);
    assert_eq!(forget(&mut s, "/home/nonos/b.txt", PID), 0);
    assert_eq!(disk::get(STORE_BASE_LBA, SPAN), before, "nothing written");
    assert_eq!(forget(&mut s, "/capsules/x", PID), EACCES);
    set_keeping(false);
}

#[test]
fn a_forget_cut_at_any_sector_leaves_the_kept_copy_or_nothing_of_it() {
    set_keeping(true);
    let data = bytes(9, 9000);
    let path = "/home/nonos/a.txt";
    let old = digests(&[(String::from(path), data.clone())]);
    drop(kept_before(path, &data));
    every_cut(
        &|| {
            let mut s = made_again(path, &data);
            let _ = forget(&mut s, path, PID);
        },
        &|cut, got| {
            let (got, _) = got.expect("the store still loads");
            assert!(got == old || got.is_empty(), "cut at {cut}: {got:?}");
        },
    );
    set_keeping(false);
}
