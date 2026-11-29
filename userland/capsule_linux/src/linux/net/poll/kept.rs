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

//! A parked poll's `struct pollfd` array, read at its first try and kept for its retries, as
//! Linux copies it in once. The revents go back when it answers or times out.

use alloc::vec::Vec;
use core::cell::RefCell;

use super::super::ready_sets::poll_count;
use super::{answer::answer, answer::POLLFD_LEN, ready::ready};
use crate::linux::{abi::errno, file::MAX_FDS, guest::Guest};

struct Kept(RefCell<Vec<(u32, u64, Vec<u8>)>>);
// SAFETY: the serve loop is the only thread that answers a guest's calls.
unsafe impl Sync for Kept {}
static KEPT: Kept = Kept(RefCell::new(Vec::new()));

/// Thread `tid` makes a new call: nothing kept is its.
pub fn begin(tid: u32) {
    KEPT.0.borrow_mut().retain(|k| k.0 != tid);
}

/// Only the arrays of the threads `parked` names stay kept.
pub fn keep_only(parked: impl Fn(u32) -> bool) {
    KEPT.0.borrow_mut().retain(|k| parked(k.0));
}

/// The array kept for thread `tid`'s poll at `at`, if one is.
pub fn array(tid: u32, at: u64) -> Option<Vec<u8>> {
    KEPT.0.borrow().iter().find(|k| k.0 == tid && k.1 == at).map(|k| k.2.clone())
}

/// Thread `tid`'s poll of `count` entries at `at`: its answer, or None yet.
pub fn retry(guest: &mut Guest, tid: u32, at: u64, count: u64) -> Option<u64> {
    let count = poll_count(count, MAX_FDS as u64);
    let Ok(count) = count else { return count.err().map(errno::fail) };
    let fault = Some(errno::fail(errno::EFAULT));
    let Some(len) = (count as usize).checked_mul(POLLFD_LEN).filter(|&l| l > 0) else {
        return if count == 0 { Some(errno::ok(0)) } else { fault };
    };
    let Some(mut raw) = take(tid, at).or_else(|| guest.read(at, len)) else { return fault };
    let hits = answer(&mut raw, |fd| ready(guest, fd));
    if hits == 0 {
        KEPT.0.borrow_mut().push((tid, at, raw));
        return None;
    }
    if guest.write(at, &raw) < len as i64 {
        return fault;
    }
    Some(errno::ok(hits))
}

/// A poll that timed out: its kept array, every revents zero, goes back.
pub fn expire(guest: &mut Guest, tid: u32, at: u64) {
    take(tid, at).map(|raw| guest.write(at, &raw));
}

fn take(tid: u32, at: u64) -> Option<Vec<u8>> {
    let held = KEPT.0.borrow().iter().position(|k| k.0 == tid && k.1 == at)?;
    Some(KEPT.0.borrow_mut().swap_remove(held).2)
}
