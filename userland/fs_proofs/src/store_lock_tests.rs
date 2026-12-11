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

//! Advisory locks as flock(2) keeps them: any number of shared holders or
//! one exclusive, held by a handle, refused (never waited on) while another
//! handle conflicts, and let go when the handle closes or its owner ends.

use crate::vfs_store::{conflicts, Lock, Store, StoreError};

const A: u32 = 10;
const B: u32 = 11;

fn opened(s: &mut Store, pid: u32) -> u32 {
    s.open("/f", pid, crate::store::OpenMode::REPLACE).expect("open")
}

#[test]
fn the_conflict_table_is_flocks() {
    use Lock::{Exclusive as X, Shared as S, Unlocked as U};
    assert!(!conflicts(S, [S, S, U]));
    assert!(conflicts(S, [X]));
    assert!(conflicts(X, [S]));
    assert!(conflicts(X, [X]));
    assert!(!conflicts(X, [U, U]));
    assert!(!conflicts(U, [X]), "letting go never waits");
    assert!(!conflicts(X, []));
}

#[test]
fn shared_locks_coexist_and_keep_an_exclusive_one_out() {
    let mut s = Store::new();
    let (a, b, c) = (opened(&mut s, A), opened(&mut s, B), opened(&mut s, B));
    assert_eq!(s.lock(a, A, Lock::Shared), Ok(()));
    assert_eq!(s.lock(b, B, Lock::Shared), Ok(()));
    assert_eq!(s.lock(c, B, Lock::Exclusive), Err(StoreError::WouldBlock));
    assert_eq!(s.lock(a, A, Lock::Unlocked), Ok(()));
    assert_eq!(s.lock(c, B, Lock::Exclusive), Err(StoreError::WouldBlock), "b still shares");
    assert_eq!(s.lock(b, B, Lock::Unlocked), Ok(()));
    assert_eq!(s.lock(c, B, Lock::Exclusive), Ok(()));
}

#[test]
fn a_handle_may_change_its_own_lock_either_way() {
    let mut s = Store::new();
    let a = opened(&mut s, A);
    assert_eq!(s.lock(a, A, Lock::Exclusive), Ok(()));
    assert_eq!(s.lock(a, A, Lock::Shared), Ok(()));
    assert_eq!(s.lock(a, A, Lock::Exclusive), Ok(()));
}

#[test]
fn closing_the_handle_lets_its_lock_go() {
    let mut s = Store::new();
    let (a, b) = (opened(&mut s, A), opened(&mut s, B));
    assert_eq!(s.lock(a, A, Lock::Exclusive), Ok(()));
    assert_eq!(s.lock(b, B, Lock::Shared), Err(StoreError::WouldBlock));
    s.close(a, A).unwrap();
    assert_eq!(s.lock(b, B, Lock::Shared), Ok(()));
}

#[test]
fn a_lock_is_on_one_file_and_by_its_owner_alone() {
    let mut s = Store::new();
    let a = opened(&mut s, A);
    let g = s.open("/g", B, crate::store::OpenMode::REPLACE).unwrap();
    assert_eq!(s.lock(a, A, Lock::Exclusive), Ok(()));
    assert_eq!(s.lock(g, B, Lock::Exclusive), Ok(()), "another file is free");
    assert_eq!(s.lock(a, B, Lock::Unlocked), Err(StoreError::BadFd), "not B's handle");
}

#[test]
fn a_process_that_ends_lets_its_locks_go() {
    let mut s = Store::new();
    let (a, b) = (opened(&mut s, A), opened(&mut s, B));
    assert_eq!(s.lock(a, A, Lock::Exclusive), Ok(()));
    assert_eq!(s.close_ended(|pid| pid != A), 1);
    assert_eq!(s.lock(b, B, Lock::Exclusive), Ok(()));
}
