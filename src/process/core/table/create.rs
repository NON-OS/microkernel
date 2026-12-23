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

//! Process creation: `create_process` and its memory, parent-override and
//! installing variants, all through `create_flagged`, which builds the PCB
//! and enters it in the table.

use core::sync::atomic::Ordering;

use super::super::types::{Pid, Priority, ProcessState};
use super::build_pcb::{build_pcb, Standing};
use super::current_pid::CURRENT_PID;
use super::enter::Refused;
use super::inherit::compute_inherited_caps;
use super::pid::allocate_tid;
#[cfg(not(feature = "nonos-staged-load"))]
use super::types::PROCESS_TABLE;
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;
use crate::security::workbench::rule::label::{spawn_label, SpawnLabel};

pub fn create_process(
    name: &str,
    state: ProcessState,
    prio: Priority,
) -> Result<Pid, &'static str> {
    create_process_with_mem(name, state, prio, 0)
}

pub fn create_process_with_mem(
    name: &str,
    state: ProcessState,
    prio: Priority,
    mem_kb: u64,
) -> Result<Pid, &'static str> {
    create_process_with_parent(name, state, prio, mem_kb, None)
}

/// Same as `create_process_with_mem`, but lets a spawn site attribute the new
/// process to a kernel-attested `parent_override` pid instead of the calling
/// process.
pub(crate) fn create_process_with_parent(
    name: &str,
    state: ProcessState,
    prio: Priority,
    mem_kb: u64,
    parent_override: Option<AttestedParent>,
) -> Result<Pid, &'static str> {
    create_flagged(name, state, prio, mem_kb, parent_override, 0)
        .map(|(pid, _)| pid)
        .map_err(Refused::why)
}

/* `flags` are set on the PCB before it is visible in the table. */
pub(super) fn create_flagged(
    name: &str,
    state: ProcessState,
    prio: Priority,
    mem_kb: u64,
    parent_override: Option<AttestedParent>,
    flags: u64,
) -> Result<(Pid, Pid), Refused> {
    if name.is_empty() {
        return Err("empty name".into());
    }
    super::super::copy_mark::label_admitted(name, flags)?;
    let pid = allocate_tid().ok_or("pid space exhausted")?;
    let parent_pid = parent_override
        .map(AttestedParent::pid)
        .unwrap_or_else(|| CURRENT_PID.load(Ordering::Relaxed));
    let caps = compute_inherited_caps(pid, parent_pid);
    /*
     * The caller workbench and those of the beneficiary: a broker spawning for a
     * member makes a member, and a member asking a broker makes one too.
     * Two different workbenches in one spawn are refused. Nothing here can
     * launch into a workbench: that is that of the shell, through its own call.
     */
    let caller = super::workbench::workbench_of(CURRENT_PID.load(Ordering::Relaxed));
    let behalf = parent_override.and_then(|p| super::workbench::workbench_of(p.pid()));
    let workbench = match spawn_label(caller, behalf, None, false) {
        SpawnLabel::Refused => {
            return Err("caller and beneficiary are in different workbenches".into())
        }
        SpawnLabel::Unlabelled => None,
        SpawnLabel::Member(w) => Some(w),
    };
    let pcb = build_pcb(
        pid,
        parent_pid,
        name,
        state,
        prio,
        mem_kb / 4,
        Standing::new(caps, workbench),
        None,
    )?;
    crate::process::address_space::lifecycle::allocate(&pcb)?;
    crate::process::caps::rebind_address_space(&pcb).ok_or("boot session nonce missing")?;
    pcb.flags.fetch_or(flags, Ordering::Release);
    let key = crate::capabilities::held::key_of(&pcb);
    #[cfg(feature = "nonos-staged-load")]
    super::enter::enter(pcb, parent_override.map(|_| parent_pid))?;
    #[cfg(not(feature = "nonos-staged-load"))]
    PROCESS_TABLE.add(pcb);
    crate::capabilities::held::open_process(pid, key, caps)
        .then_some(())
        .ok_or_else(|| no_table(pid))?;
    Ok((pid, parent_pid))
}

/// A process whose capability table could not open (no memory for it) is
/// not left to run without one: it is ended before it starts, and the
/// spawn refused.
fn no_table(pid: Pid) -> Refused {
    crate::process::exit::teardown(
        pid,
        crate::syscall::microkernel::errnos::ERRNO_NOMEM as i32,
        false,
    );
    "no memory for the capability table".into()
}
