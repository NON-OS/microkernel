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

//! Condition 1 of the second review: the records of a staged call are in its
//! entry from the first byte, within `RECORDS_MAX` buffers and
//! `RECORDS_BYTES_MAX` bytes, and every release path takes them back:
//! `finish` before it zeroes, `orphan` at once.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::books_run::{RECORDS_BYTES_MAX, RECORDS_MAX};
use super::stage::flow::{finish, orphan};
use super::stage::flow_call::{claim, keep_record, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

fn held(h: &Host) -> (usize, usize) {
    let e = h.books.slots.iter().flatten().next().expect("the entry");
    (e.records.iter().flatten().count(), e.record_bytes)
}

#[test]
fn records_past_their_bounds_are_refused_and_nothing_is_kept() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 4, &a, (Class::Broker, pages(16))).expect("room");
    assert!(keep_record(&mut h, &t, vec![0; RECORDS_BYTES_MAX - 3]).is_ok());
    assert_eq!(keep_record(&mut h, &t, vec![0; 4]), Err(ERRNO_NOMEM));
    assert_eq!(held(&h), (1, RECORDS_BYTES_MAX - 3));
    for _ in 1..RECORDS_MAX {
        assert!(keep_record(&mut h, &t, vec![0; 1]).is_ok());
    }
    assert_eq!(keep_record(&mut h, &t, Vec::new()), Err(ERRNO_NOMEM));
    assert_eq!(held(&h), (RECORDS_MAX, RECORDS_BYTES_MAX));
    finish(&mut h, t);
}

#[test]
fn finish_drops_the_records_before_its_first_zero() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 4, &a, (Class::Spawn, pages(48))).expect("room");
    assert!(keep_record(&mut h, &t, vec![1; 4096]).is_ok());
    assert!(pace(&mut h, &t).is_ok());
    assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
    h.at_pause = Some(Box::new(|b| {
        let e = b.slots.iter().flatten().next().expect("the entry");
        assert!(e.records.iter().all(Option::is_none), "records held across a pause of finish");
    }));
    finish(&mut h, t);
    assert_eq!((h.pauses, h.freed()), (2, 1));
}

#[test]
fn orphan_drops_the_records_at_once_and_a_dying_entry_takes_none() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 4, &a, (Class::Open, pages(16))).expect("room");
    assert!(keep_record(&mut h, &t, vec![1; 100]).is_ok());
    orphan(&mut h, 4);
    assert_eq!(held(&h).0, 0);
    assert_eq!(keep_record(&mut h, &t, vec![1; 1]), Err(ERRNO_NOMEM));
    assert_eq!(held(&h).0, 0);
}
