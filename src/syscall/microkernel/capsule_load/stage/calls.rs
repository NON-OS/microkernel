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

//! The stage books for the rest of the kernel (ADR 0004): `orphan` from
//! process finalize, `step_dying` from the tick of every CPU and
//! `check_reused` where pids are handed out; and the steps of a staged call,
//! from the take of step 4 to `finish` on its return.

use alloc::vec::Vec;

use super::super::stage_bounds::{Class, Pages};
use super::books_run::Records;
use super::entry::Ticket;
use super::flow_take::AccountOf;
use super::hands::Hands;
use super::kernel::Kernel;
use super::{flow, flow_call, flow_take};
use crate::syscall::microkernel::errnos::ERRNO_PERM;

/// The thread `pid` is finalized: its `Live` entry, if any, is `Dying`.
pub(crate) fn orphan(pid: u32) {
    flow::orphan(&mut Kernel, pid);
}

/// One unit of one dying run, from a tick that holds no kernel lock.
pub(crate) fn step_dying() {
    flow::step_dying(&mut Kernel, crate::smp::current_cpu_id());
}

/// Tell of a `Live` entry under `pid`, handed out again; none can exist.
pub(crate) fn check_reused(pid: u32) {
    flow::check_reused(&mut Kernel, pid);
}

/// Step 4 for the calling thread, its call of `class` staging `pages`
/// frames charged to the account of `of`: ENOMEM with no room, EPERM from no
/// thread or once the account is gone.
pub(crate) fn take(of: &impl AccountOf, class: Class, pages: Pages) -> Result<Ticket, i64> {
    let pid = crate::process::current_pid().ok_or(ERRNO_PERM)?;
    flow_take::take(&mut Kernel, pid, of, (class, pages))
}

/// Step 5: a record buffer moved into the entry before the call next yields.
pub(crate) fn keep_record(t: &Ticket, record: Vec<u8>) -> Result<(), i64> {
    flow_call::keep_record(&mut Kernel, t, record)
}

/// Step 7: the rate, then the search gate: EAGAIN.
pub(crate) fn pace(t: &Ticket) -> Result<(), i64> {
    flow_call::pace(&mut Kernel, t)
}

/// Step 8: the run of the frames of the image, promised, charged and claimed
/// from its promise, or ENOMEM; its first byte. `parent` is only named.
pub(crate) fn claim(t: &Ticket, parent: u32) -> Result<u64, i64> {
    flow_call::claim(&mut Kernel, t, usable(), parent)
}

/// The frames of RAM every share is a function of (`stage_bounds.rs`).
pub(crate) fn usable() -> usize {
    let usable = crate::memory::phys::total_memory() / crate::memory::phys::PAGE_SIZE_U64;
    usize::try_from(usable).unwrap_or(usize::MAX)
}

/// After the last yield of the stage (step 10): the records, out of the
/// entry for the checks that read them again.
pub(crate) fn records_back(t: &Ticket) -> Records {
    Kernel.hold(|b| b.unload(t))
}

/// The child and the measurement a quarantine line of the run names.
pub(crate) fn imprint(t: &Ticket, child: u32, measurement: [u8; 32]) {
    flow_call::imprint(&mut Kernel, t, child, measurement);
}

/// Step 13, on every return of a staged call.
pub(crate) fn finish(t: Ticket) {
    flow::finish(&mut Kernel, t);
}
