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

//! The handle an open makes after its caller gave up waiting is closed by
//! the caller's next request (fdtable/close_last.rs, OP_CLOSE_LAST), so a
//! caller asking while vfs is slow does not run out of handles. Before,
//! each late open left one handle open until the caller ended; policy,
//! asking for its records every quarter second, reached the 512 a caller
//! may hold, and then every open it made was refused.

use crate::store::OpenMode;
use crate::vfs_store::{Store, StoreError};

const POLICY: u32 = 40;
const OTHER: u32 = 41;
const KERNEL: u32 = 0;

const CLIENT: &str = include_str!("../../app_skeleton/src/clients/vfs/read_file.rs");
const CLIENT_OPS: &str = include_str!("../../app_skeleton/src/clients/vfs/types.rs");
const VFS_OPS: &str = include_str!("../../capsule_vfs/src/protocol/types.rs");

fn store() -> Store {
    let mut s = Store::new();
    s.mkdir("/nonos", KERNEL).expect("nonos");
    let fd = s.open("/nonos/values", KERNEL, OpenMode::CREATE).expect("make");
    s.write(fd, KERNEL, b"kept values").expect("write");
    s.close(fd, KERNEL).expect("close");
    s
}

#[test]
fn the_handle_a_late_open_made_is_closed_by_the_next_request() {
    let mut s = store();
    let _late = s.open("/nonos/values", POLICY, OpenMode::READ).expect("late open");
    assert_eq!(s.held_by(POLICY), 1);
    assert!(s.close_last(POLICY), "closed");
    assert_eq!(s.held_by(POLICY), 0);
    assert!(!s.close_last(POLICY), "nothing more to close");
}

#[test]
fn a_caller_asking_through_a_slow_store_never_runs_out_of_handles() {
    let mut s = store();
    for _ in 0..2_000 {
        s.open("/nonos/values", POLICY, OpenMode::READ).expect("each late open is served");
        s.close_last(POLICY);
    }
    let fd = s.open("/nonos/values", POLICY, OpenMode::READ).expect("the open that is answered");
    assert_eq!(s.read(fd, POLICY, 64), Ok(b"kept values".to_vec()));
}

#[test]
fn a_handle_in_use_or_another_callers_is_never_the_one_closed() {
    let mut s = store();
    let read = s.open("/nonos/values", POLICY, OpenMode::READ).expect("open");
    s.read(read, POLICY, 4).expect("read some");
    assert!(!s.close_last(POLICY), "a handle that has been read is the caller's own business");
    assert_eq!(s.read(read, POLICY, 64), Ok(b" values".to_vec()));
    let theirs = s.open("/nonos/values", OTHER, OpenMode::READ).expect("theirs");
    assert!(!s.close_last(POLICY), "a later open by another caller is not this caller's");
    assert_eq!(s.read(theirs, OTHER, 4), Ok(b"kept".to_vec()));
    assert_eq!(s.close(read, POLICY), Ok(()));
    let _ = StoreError::BadFd;
}

#[test]
fn the_client_closes_after_an_open_that_got_no_answer() {
    let open = CLIENT.find("super::types::OP_OPEN").expect("the open");
    let late = CLIENT[open..].find("Err(_) => {").expect("its failure") + open;
    let named = CLIENT[late..].find("OP_CLOSE_LAST").expect("closed after it") + late;
    let sent = CLIENT[named..].find("call_within(port, close,").expect("and sent") + named;
    let back = CLIENT[sent..].find("return Err(ReadFailed::Late)").expect("then late") + sent;
    assert!(CLIENT[late..back].lines().count() < 7, "right after the open failed");
    assert!(line(VFS_OPS).is_some());
    assert_eq!(line(CLIENT_OPS), line(VFS_OPS), "the client and vfs number it alike");
}

fn line(src: &'static str) -> Option<&'static str> {
    src.lines().find(|l| l.starts_with("pub const OP_CLOSE_LAST")).map(str::trim)
}
