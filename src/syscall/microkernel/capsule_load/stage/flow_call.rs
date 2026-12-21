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

//! The steps of a staged call on the books before `finish` (ADR 0004, checks
//! page): the records of step 5, the rate and the gate of step 7 and the
//! promise and the claim of step 8; the take of step 4 is in `flow_take.rs`.
//! Each refusal is a Linux errno and leaves the books as they were, but for
//! the rate it counted.

use alloc::vec::Vec;

use super::super::stage_bounds::GATE_TRIES;
use super::entry::{Imprint, Ticket};
use super::hands::{Hands, Note};
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_NOMEM};

/// Step 5: move a record buffer into the entry, or ENOMEM past its bounds.
pub(crate) fn keep_record<H: Hands>(h: &mut H, t: &Ticket, record: Vec<u8>) -> Result<(), i64> {
    h.hold(|b| b.keep_record(t, record)).map_err(|_| ERRNO_NOMEM)
}

/// Step 7: the rate of the class in the account, then the search gate of the
/// class, asked `GATE_TRIES` times with a pause between: EAGAIN.
pub(crate) fn pace<H: Hands>(h: &mut H, t: &Ticket) -> Result<(), i64> {
    let now = h.second();
    if !h.hold(|b| b.pace(t, now)) {
        return Err(ERRNO_AGAIN);
    }
    for ask in 0..GATE_TRIES {
        if ask != 0 {
            h.pause();
        }
        if h.hold(|b| b.enter_gate(t)) {
            return Ok(());
        }
    }
    Err(ERRNO_AGAIN)
}

/// Step 8: promise the frames of the image and move the promise into the
/// entry, charge them, with no yield between, then claim the run from the
/// promise with the lock of the books let go, a search that yields between
/// its holds, and record it, or ENOMEM with the charge given back. The
/// promise is given back and the gate let go either way. A thread killed in
/// the search never returns; `orphan` gives its entry to the drain. The
/// first byte of the run. `parent`, the pid the load is for, is only named.
pub(crate) fn claim<H: Hands>(
    h: &mut H,
    t: &Ticket,
    usable: usize,
    parent: u32,
) -> Result<u64, i64> {
    let pages = h.hold(|b| b.pages_of(t));
    let promise = pages.and_then(|pages| h.promise(pages));
    if let (Some(pages), None) = (pages, &promise) {
        h.line(&Note::Reserve { pages: pages.get(), parent });
    }
    let kept = promise.is_some_and(|p| h.hold(|b| b.keep_promise(t, p)).is_none());
    let charged = if kept { h.hold(|b| b.charge(t, usable)) } else { None };
    let run = charged.and_then(|pages| h.claim(pages).ok().map(|start| (start, pages)));
    let live = if let Some((start, pages)) = run {
        if let Some((live, promise)) = h.hold(|b| b.attach(t, start)) {
            drop(promise);
            live
        } else if h.hold(|b| b.adopt(t, start)) {
            false
        } else {
            let lost = h.hold(|b| b.lose(pages));
            h.line(&Note::Lost { pages: pages.get(), lost });
            false
        }
    } else {
        drop(h.hold(|b| b.uncharge(t)));
        false
    };
    h.hold(|b| b.leave_gate(t.serial));
    run.filter(|_| live).map(|(start, _)| start).ok_or(ERRNO_NOMEM)
}

/// Name the child and the measurement a quarantine line of the run reports.
pub(crate) fn imprint<H: Hands>(h: &mut H, t: &Ticket, child: u32, measurement: [u8; 32]) {
    h.hold(|b| b.imprint(t, Imprint { child, measurement }));
}
