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

//! The one send path into an inbox: it must exist, and unless the kernel
//! owns it, its owner must still be alive; then the bounds of the inbox,
//! and the owner woken once the message is in.

use super::enqueue_wake::woken;
use super::error::StrictEnqueueError;
use super::registry::{KERNEL_OWNER, REGISTRY};
use crate::ipc::nonos_channel::IpcMessage;

/// Strict enqueue. The inbox must exist; if its owner is not
/// `KERNEL_OWNER`, that pid must still be in `PROCESS_TABLE`. No
/// auto-registration. The liveness check covers the race
/// where exit teardown unregisters the endpoint+inbox between a
/// caller `lookup_service` and the enqueue.
pub fn try_enqueue_strict(module: &str, mut msg: IpcMessage) -> Result<(), StrictEnqueueError> {
    // Stamped with the workbench generation of the sender before any inbox lock.
    if msg.stamp.is_none() {
        msg.stamp = crate::security::workbench::gate::stamp();
    }
    let owner = REGISTRY.read().map.get(module).ok_or(StrictEnqueueError::MissingInbox)?.owner();
    // A zombie stays in the table until its tables are freed; it reads no
    // more mail, so it is dead to a sender as it is to `sys_pid_alive`. The
    // state is read with the registry unlocked, so no lock is held across both.
    if owner != KERNEL_OWNER && !owner_lives(owner) {
        return Err(StrictEnqueueError::DeadOwner);
    }
    let reg = REGISTRY.read();
    let inbox = reg.map.get(module).ok_or(StrictEnqueueError::MissingInbox)?;
    if inbox.owner() != owner {
        return Err(StrictEnqueueError::DeadOwner);
    }
    let sent = inbox.try_enqueue(msg).map_err(StrictEnqueueError::QueueFull);
    drop(reg);
    // After the message is in, so a receiver that read its token before
    // finding the inbox empty refuses to sleep (enqueue_wake.rs).
    if let Some(pid) = woken(owner, KERNEL_OWNER, sent.is_ok()) {
        crate::sched::wake_process(pid);
    }
    sent
}

fn owner_lives(pid: u32) -> bool {
    use crate::process::nonos_core::ProcessState;
    match crate::process::get_process_table().find_by_pid(pid) {
        Some(pcb) => {
            !matches!(*pcb.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
        }
        None => false,
    }
}
