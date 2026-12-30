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

//! The development line for a user fault (`fault_said_rule`), said before the
//! process ends on it (`policy::deliver_user_fault`). At most `MOST_SAID`
//! lines a boot.

use super::cause::TrapCause;
use super::class::FaultKind;
use super::frame::TrapFrame;

/// At most this many fault lines a boot.
const MOST_SAID: u32 = 64;
static SAID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// The development line for a user fault (fault_said_rule.rs).
pub(super) fn say<F: TrapFrame>(frame: &F, kind: FaultKind, cause: &TrapCause, signo: u8) {
    use super::cause::FaultAccess;
    use core::sync::atomic::Ordering;
    if !cfg!(feature = "capsule-serial-debug") || SAID.fetch_add(1, Ordering::Relaxed) >= MOST_SAID
    {
        return;
    }
    let Some(tid) = crate::process::current_pid() else {
        return;
    };
    let Some(pcb) = crate::process::core::PROCESS_TABLE.try_find_by_pid(tid).flatten() else {
        return;
    };
    let pid = match pcb.thread_group_id() {
        0 => tid,
        g => g,
    };
    let rsp = frame.stack_pointer();
    let what = match cause {
        TrapCause::PageFault(pf) => {
            let access = match pf.access {
                FaultAccess::Read => "read",
                FaultAccess::Write => "write",
                FaultAccess::InstructionFetch => "fetch",
            };
            super::fault_said_rule::page(access, pf.present, pf.fault_address, rsp)
        }
        other => alloc::format!("{kind:?} fault ({other:?})"),
    };
    // Never wait on a name: a fault may come with any lock held.
    let Some(name) = pcb.name.try_lock() else {
        return;
    };
    let text = super::fault_said_rule::line(
        name.as_str(),
        pid,
        tid,
        &what,
        frame.instruction_pointer(),
        rsp,
        signo,
    );
    drop(name);
    crate::sys::serial::println(text.as_bytes());
}
