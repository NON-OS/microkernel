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
//! `ioprio_get` and `ioprio_set`: a per-process I/O priority, kept and
//! reported as Linux reports it, for the processes `named` finds. NONOS
//! orders no I/O by it.

use alloc::vec::Vec;
use core::cell::RefCell;

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::ioprio_word::{check, effective, Refusal, CLASS_NONE};
use super::nice::nice_of;
use super::who::named;

struct Kept(RefCell<Vec<(u32, u32)>>);

/*
 * SAFETY: one personality process serves one family from one serve loop,
 * answering one call at a time, so no two borrows can overlap.
 */
unsafe impl Sync for Kept {}

static KEPT: Kept = Kept(RefCell::new(Vec::new()));

fn kept(kernel: u32) -> u32 {
    KEPT.0.borrow().iter().find(|(p, _)| *p == kernel).map_or(CLASS_NONE, |(_, w)| *w)
}

/* IOPRIO_WHO_PROCESS, _PGRP and _USER are one above PRIO_PROCESS and the rest. */
fn processes(guest: &Guest, which: u64, who: u64) -> Result<Vec<u32>, i64> {
    named(guest, which.wrapping_sub(1), who)
}

/* Of several processes, the best priority: the lowest word. */
pub fn ioprio_get(guest: &Guest, which: u64, who: u64) -> u64 {
    match processes(guest, which, who) {
        Ok(all) => {
            let best = all.iter().map(|k| effective(kept(*k), nice_of(*k))).min();
            errno::ok(best.unwrap_or(0) as u64)
        }
        Err(e) => errno::fail(e),
    }
}

pub fn ioprio_set(guest: &Guest, which: u64, who: u64, word: u64) -> u64 {
    let word = word as u32;
    match check(word) {
        Err(Refusal::Privilege) => return errno::fail(errno::EPERM),
        Err(Refusal::Invalid) => return errno::fail(errno::EINVAL),
        Ok(()) => {}
    }
    let all = match processes(guest, which, who) {
        Ok(all) => all,
        Err(e) => return errno::fail(e),
    };
    let mut table = KEPT.0.borrow_mut();
    for k in all {
        table.retain(|(p, _)| *p != k);
        table.push((k, word));
    }
    errno::ok(0)
}
