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

//! One lock per address space, held by MkMprotect from its check of the
//! pages to the end of its TLB round, by MkMunmap around its unmap and by
//! MkMmap from its check of the range to the end of its rollback. Without
//! it a page MkMprotect found executable could be unmapped, mapped again
//! writable and written by another thread between the check and the change,
//! and then be made executable; and a change let go before its round could
//! leave another CPU running a page another call has meanwhile made
//! writable.
//!
//! The lock is the slot the exact ASID claims (space_claims.rs), so only
//! callers of one space wait on each other. The holder may walk a range of
//! up to 2560 MiB; a waiter takes the interrupts pending on its CPU between
//! tries, as the walk does every WINDOW_PAGES pages (va/window.rs), and
//! answers shootdowns, so no CPU sits masked behind it (NKA-2026-077). It is
//! the first lock of a call: nothing is held while it is waited for, and
//! the busy mark, the paging manager and the pin gate come after it. A
//! wait that lasts says so once, as a `lock_responsive` wait does
//! (smp::LongWait); a caller that finds no slot within CLAIM_TRIES tries
//! answers EAGAIN, holding nothing and having changed nothing.

use crate::smp::{lock_responsive, serve_shootdowns, LongWait, TicketGuard, TicketMutex, MAX_CPUS};
use crate::syscall::microkernel::errnos::ERRNO_AGAIN;

use super::space_claims::{claim_within, Claims};
use super::va::take_pending_interrupts;

/// Every caller holds a CPU from its claim to its release, as a syscall is
/// never switched away from in the kernel, so a slot per CPU is always free
/// for a space that has none.
const SLOTS: usize = MAX_CPUS;

/// Held only to find or free a slot, never while a space lock is waited for.
static CLAIMS: TicketMutex<Claims<SLOTS>> = TicketMutex::new(Claims::new());

static SPACES: [TicketMutex<()>; SLOTS] = [const { TicketMutex::new(()) }; SLOTS];

/// The lock of one address space, held; let go, then the slot released.
pub(super) struct SpaceHeld {
    slot: usize,
    held: Option<TicketGuard<'static, ()>>,
}

impl Drop for SpaceHeld {
    fn drop(&mut self) {
        drop(self.held.take());
        lock_responsive(&CLAIMS).release(self.slot);
    }
}

/// The address space of the caller, held. Found again under the lock, so a
/// space the process left meanwhile is not the one held. Ok(None) when the
/// caller has no address space; Err(EAGAIN) when no slot was found.
pub(super) fn hold_own() -> Result<Option<(u32, SpaceHeld)>, i64> {
    loop {
        let Some(asid) = super::va::own_asid() else { return Ok(None) };
        let held = hold(asid).ok_or(ERRNO_AGAIN)?;
        match super::va::own_asid() {
            Some(now) if now == asid => return Ok(Some((asid, held))),
            Some(_) => {}
            None => return Ok(None),
        }
    }
}

/// Wait for the lock of `asid`, interrupts let in between tries. None,
/// with one line said, when no slot was free within CLAIM_TRIES tries.
fn hold(asid: u32) -> Option<SpaceHeld> {
    let Some(slot) = claim_within(|| lock_responsive(&CLAIMS).claim(asid), between_tries) else {
        crate::sys::serial::println(b"[SPACE] no lock slot free, EAGAIN");
        return None;
    };
    let lock = &SPACES[slot % SLOTS];
    let number = lock.draw();
    let mut wait = LongWait::begin(lock);
    loop {
        if let Some(held) = lock.served(number) {
            wait.taken();
            return Some(SpaceHeld { slot, held: Some(held) });
        }
        between_tries();
        wait.again();
    }
}

/// What a waiter does between two tries: no lock is held, so the interrupts
/// pending on this CPU are taken, then shootdowns answered.
fn between_tries() {
    take_pending_interrupts();
    serve_shootdowns();
    core::hint::spin_loop();
}
