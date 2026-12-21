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

//! The paths that give a run back (ADR 0004, teardown page): `finish` on
//! every return of a staged call, `orphan` from process finalize, and the
//! drain of dying runs at the tick of every CPU. Each step holds the lock of
//! the books once; a unit is zeroed and a run freed with it let go. The
//! steps of a call before `finish` are in `flow_call.rs`.

use super::super::stage_bounds::IMAGE_PAGES_MAX;
use super::entry::{Release, Ticket, Worker};
use super::hands::{Hands, Note};
use super::work::{Begin, End, Pick, UNIT_PAGES};
use crate::memory::phys::allocator::FreeReport;

/// Steps of one run at most: every unit, then its free.
pub(super) const RUN_STEPS: usize = IMAGE_PAGES_MAX / UNIT_PAGES + 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Step {
    Idle,
    Worked,
    Freed,
}

/// One unit of the entry `pick` allows, or its free once it is zeroed whole.
pub(crate) fn step<H: Hands>(h: &mut H, worker: Worker, pick: Pick) -> Step {
    let unit = match h.hold(|b| b.begin(worker, pick)) {
        Begin::Nothing => return Step::Idle,
        Begin::Free(rel) => return release(h, &rel),
        Begin::Unit(u) => u,
    };
    if !h.zero(unit.start, unit.from, unit.pages) {
        // Never freed unzeroed: the run is withheld and counted lost.
        let Some((rel, pages, lost)) = h.hold(|b| b.fault(worker, &unit)) else {
            return Step::Idle;
        };
        h.line(&Note::Lost { pages: pages.get(), lost });
        return release(h, &rel);
    }
    match h.hold(|b| b.end(worker, &unit)) {
        End::Free(rel) => release(h, &rel),
        End::More => Step::Worked,
        End::Refused => Step::Idle,
    }
}

/// Free the run of an entry the caller made `Freed`, with no yield since,
/// then settle the entry and write the line the free calls for.
fn release<H: Hands>(h: &mut H, rel: &Release) -> Step {
    let report = match rel.run {
        Some((start, pages)) => h.free(start, pages),
        None => FreeReport::Freed,
    };
    let (gone, note) = h.hold(|b| b.settle(rel, report));
    drop(gone);
    if let Some(n) = note {
        h.line(&n);
    }
    Step::Freed
}

/// Step 13, on every return of a staged call: drop the records, zero the run
/// a unit at a time with a pause after each, then free it and give the
/// entry back. A call made `Dying` meanwhile leaves the rest to the drain.
pub(crate) fn finish<H: Hands>(h: &mut H, t: Ticket) {
    let (slot, serial, pid) = (t.slot, t.serial, t.pid);
    drop(h.hold(move |b| b.unload(&t)));
    for _ in 0..RUN_STEPS {
        match step(h, Worker::Call(pid), Pick::Mine(slot, serial)) {
            Step::Worked => h.pause(),
            Step::Idle | Step::Freed => return,
        }
    }
}

/// Process finalize: the `Live` entry of `pid` made `Dying`, its records
/// dropped with the lock let go, and a line, which the stage lane reads
/// before the idle line that shows the drain gave it all back.
pub(crate) fn orphan<H: Hands>(h: &mut H, pid: u32) {
    if let Some(given) = h.hold(|b| b.make_dying(pid)) {
        drop(given);
        h.line(&Note::Orphan { pid });
    }
}

/// The tick of CPU `cpu`: one unit of one dying run, and the idle line when
/// one is due.
pub(crate) fn step_dying<H: Hands>(h: &mut H, cpu: u32) {
    let _ = step(h, Worker::Cpu(cpu), Pick::AnyDying);
    let now = h.second();
    if let Some(lost) = h.hold(|b| b.idle(now)) {
        let (free, low) = h.free_frames();
        h.line(&Note::Idle { free, low, lost });
    }
}

/// A pid handed out again: a `Live` entry under it is told, never touched.
pub(crate) fn check_reused<H: Hands>(h: &mut H, pid: u32) {
    if h.hold(|b| b.live_at(pid)) {
        h.line(&Note::LiveAtReuse { pid });
    }
}
