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

//! The held answer of FETCH 1 ESCROW: too short to be sealed is refused, it pages
//! only to the pid and key that asked, it goes once fully served or idle.

use nonos_settle_proto::*;

const PID: u32 = 7;
const KEY: [u8; 32] = [3; 32];

fn held(len: usize, now: u64) -> (Option<HeldEscrow>, Vec<u8>) {
    let (h, first) = HeldEscrow::hold(vec![5; len], KEY, PID, now).unwrap();
    (Some(h), first)
}

#[test]
fn an_answer_too_short_to_be_sealed_or_too_long_is_refused() {
    let short = HeldEscrow::hold(vec![5; SEALED_MIN - 1], KEY, PID, 0);
    assert_eq!(short.err(), Some(EPROTO));
    let long = HeldEscrow::hold(vec![5; MAX_RELEASE + 1], KEY, PID, 0);
    assert_eq!(long.err(), Some(EPROTO));
    let (_, first) = held(SEALED_MIN, 0);
    assert_eq!(Page::parse(&first).map(|p| p.bytes.len()), Some(SEALED_MIN));
}

#[test]
fn only_the_pid_and_key_that_asked_are_paged() {
    let (mut h, first) = held(PAGE_LEN + 10, 0);
    assert_eq!(
        Page::parse(&first).map(|p| (p.total, p.bytes.len())),
        Some((PAGE_LEN as u32 + 10, PAGE_LEN))
    );
    assert!(escrow_page(&mut h, PID + 1, &KEY, PAGE_LEN as u32, 1).is_none(), "another pid");
    assert!(escrow_page(&mut h, PID, &[4; 32], PAGE_LEN as u32, 1).is_none(), "another key");
    assert!(h.is_some(), "a stranger does not drop it");
    let past = escrow_page(&mut h, PID, &KEY, PAGE_LEN as u32 + 11, 1);
    assert_eq!(past, Some(Err(EINVAL)), "past the end");
    assert!(h.is_some());
}

#[test]
fn it_goes_once_its_last_page_is_served() {
    let (mut h, _) = held(PAGE_LEN + 10, 0);
    let again = escrow_page(&mut h, PID, &KEY, 0, 1).unwrap().unwrap();
    assert_eq!(Page::parse(&again).map(|p| p.offset), Some(0));
    assert!(h.is_some(), "the first page again keeps it");
    let last = escrow_page(&mut h, PID, &KEY, PAGE_LEN as u32, 2).unwrap().unwrap();
    assert_eq!(Page::parse(&last).map(|p| p.bytes.len()), Some(10));
    assert!(h.is_none(), "served in full, it is gone");
    assert!(escrow_page(&mut h, PID, &KEY, 0, 3).is_none());
}

#[test]
fn it_goes_once_idle_and_each_page_keeps_it_alive() {
    let (mut h, _) = held(PAGE_LEN + 10, 0);
    assert!(escrow_page(&mut h, PID, &KEY, 0, ESCROW_IDLE_MS).unwrap().is_ok(), "at the limit");
    let later = 2 * ESCROW_IDLE_MS;
    assert!(escrow_page(&mut h, PID, &KEY, 0, later).unwrap().is_ok(), "a page moved the clock");
    assert_eq!(escrow_page(&mut h, PID, &KEY, 0, later + ESCROW_IDLE_MS + 1), Some(Err(ENOENT)));
    assert!(h.is_none(), "idle, it is gone");
}
