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


//! A fault ends the whole process, not only the thread that took it.
//!
//! The process is the thread group (`tgid`). A thread that faults, calls
//! outside its manifest or hands back a bad signal frame cannot go on, and
//! its siblings share its memory, so it is wrong to let them go on either:
//! one would wait forever on a lock or a reply the dead thread held, and
//! the parent waiting on the leader would wait with it. So every other
//! thread of the group ends first, by the same teardown `MkKill` uses, with
//! the same `128 + signo` status, then the faulting thread. Nothing outside
//! the group is touched.
//!
//! The thread of a foreign guest is left to its supervisor, which owns the guest
//! and ends its whole process itself, as Linux does.
//!
//! Two threads of one group may fault at once on two CPUs. The first to
//! claim the group ends the rest; a later one waits until it is made a
//! zombie and then leaves the CPU the way a thread killed from another CPU
//! does, so no thread is torn down twice at once. The wait answers TLB
//! shootdowns, since it runs with interrupts masked and the claimant
//! teardown of the shared address space may wait on this CPU. A claim names
//! its claimant: if the claimant ends before it finishes (an outside MkKill),
//! its claim goes with it (`release_claims_of`, from teardown), and a waiting
//! thread takes the claim over and finishes the work.

use alloc::vec::Vec;

use spin::Mutex;

use super::fault_select::ends;
use crate::process::core::{Pid, ProcessState, PROCESS_TABLE};

/// The groups a fault is ending now: (tgid, the thread ending it).
static ENDING: Mutex<Vec<(Pid, Pid)>> = Mutex::new(Vec::new());

/// End the process of the calling thread on a fault, with `128 + signo`.
pub fn end_group_on_fault(signo: u8) -> ! {
    end_group_on_exception(signo, signo as i32 + 128)
}

/// The same, from an x86 exception handler: a native process ends whole
/// with `128 + signo`; the thread of a foreign guest ends alone with `guest_code`,
/// the code that handler has always given it, which its supervisor reads
/// (capsule_linux `signo_of`).
pub fn end_group_on_exception(signo: u8, guest_code: i32) -> ! {
    let status = signo as i32 + 128;
    let Some(pid) = crate::process::current_pid() else {
        super::exit_and_yield(guest_code, true)
    };
    let tgid = crate::process::with_process(pid, |p| p.thread_group_id()).unwrap_or(pid);
    if tgid == 0 || crate::process::foreign::supervisor_of(pid).is_some() {
        super::exit_and_yield(guest_code, true)
    }
    // Wait for the claim of the group, or for the claimant to end this thread.
    while !claim(tgid, pid) {
        if !alive(pid) {
            super::park::park(pid)
        }
        crate::smp::serve_shootdowns();
        core::hint::spin_loop();
    }
    /*
     * Again until no sibling is left: a sibling may have started a thread
     * after a pass read the table, and that thread is a member too.
     */
    loop {
        let rest: Vec<Pid> = PROCESS_TABLE
            .get_all_processes()
            .into_iter()
            .filter(|p| ends(p.pid, p.thread_group_id(), live(&p.state), pid, tgid))
            .map(|p| p.pid)
            .collect();
        if rest.is_empty() {
            break;
        }
        for t in rest {
            super::teardown::teardown(t, status, true);
        }
    }
    crate::smp::lock_responsive(&ENDING).retain(|&(g, c)| !(g == tgid && c == pid));
    super::exit_and_yield(status, true)
}

/// Whether `me` now holds the claim on `tgid`: free, or held by a thread
/// that is no longer alive, which `me` takes over.
fn claim(tgid: Pid, me: Pid) -> bool {
    let holder = {
        let mut ending = crate::smp::lock_responsive(&ENDING);
        match ending.iter().find(|&&(g, _)| g == tgid) {
            None => {
                ending.push((tgid, me));
                return true;
            }
            Some(&(_, c)) if c == me => return true,
            Some(&(_, c)) => c,
        }
    };
    if alive(holder) {
        return false;
    }
    let mut ending = crate::smp::lock_responsive(&ENDING);
    match ending.iter_mut().find(|(g, _)| *g == tgid) {
        None => {
            ending.push((tgid, me));
            true
        }
        Some((_, c)) if *c == holder || *c == me => {
            *c = me;
            true
        }
        Some(_) => false,
    }
}

/// A thread ending gives up any claim it held, so the claim of a group never
/// outlives its claimant. Called by teardown once the thread is a zombie.
pub(super) fn release_claims_of(pid: Pid) {
    crate::smp::lock_responsive(&ENDING).retain(|&(_, c)| c != pid);
}

pub(super) fn alive(pid: Pid) -> bool {
    PROCESS_TABLE.find_by_pid(pid).is_some_and(|p| live(&p.state))
}

fn live(state: &crate::sys::sync::IrqMutex<ProcessState>) -> bool {
    !matches!(*state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
}
