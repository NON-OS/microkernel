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

//! A handle names the slot it was opened in, under that open's generation
//! (fdtable/fd_gen.rs). An unlink by another process closes the handle;
//! the slot was then handed to the next open, and the old handle, which
//! passed the owner check, wrote into that file. Now it is a bad handle.

use crate::store::OpenMode;
use crate::vfs_store::{Store, StoreError};

const A: u32 = 40;
const B: u32 = 41;
const KERNEL: u32 = 0;

fn store() -> Store {
    let mut s = Store::new();
    s.mkdir("/data", KERNEL).expect("data");
    s
}

#[test]
fn a_handle_closed_under_its_owner_never_reaches_the_file_opened_next() {
    let mut s = store();
    let old = s.open("/data/gone", A, OpenMode::CREATE).expect("open");
    s.unlink("/data/gone").expect("unlink");
    let new = s.open("/data/kept", A, OpenMode::CREATE).expect("open again");
    assert_eq!(old & 0xffff, new & 0xffff, "the same slot again");
    assert_eq!(s.write(old, A, b"meant for the gone file"), Err(StoreError::BadFd));
    assert_eq!(s.read(old, A, 8), Err(StoreError::BadFd));
    assert_eq!(s.close(old, A), Err(StoreError::BadFd));
    assert_eq!(s.read(new, A, 64), Ok(Vec::new()), "the new file was written");
    s.write(new, A, b"its own").expect("the new handle writes");
    let reader = s.open("/data/kept", B, OpenMode::READ).expect("B reads");
    assert_eq!(s.read(reader, B, 64), Ok(b"its own".to_vec()));
}

#[test]
fn a_handle_from_before_a_restart_names_nothing_after_it() {
    let mut before = store();
    before.begin_fd_era(0x0123);
    let held = before.open("/data/f", A, OpenMode::CREATE).expect("open");
    let mut after = store();
    after.begin_fd_era(0x0456);
    let mine = after.open("/data/f", A, OpenMode::CREATE).expect("open");
    assert_eq!(held & 0xffff, mine & 0xffff);
    assert_eq!(after.write(held, A, b"x"), Err(StoreError::BadFd));
}

#[test]
fn a_handle_of_any_generation_stays_below_the_bundles_and_packages() {
    for era in [0, 1, 0x1fff, 0x2000, 0xffff] {
        let mut s = store();
        s.begin_fd_era(era);
        for _ in 0..3 {
            let fd = s.open("/data/f", A, OpenMode::CREATE).expect("open");
            assert!(fd < 0x2000_0000, "era {era:#x} gave {fd:#x}");
            s.close(fd, A).expect("close");
        }
    }
}
