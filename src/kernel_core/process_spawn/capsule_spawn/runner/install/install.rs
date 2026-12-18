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

use super::super::super::launch_trace::Phase;
use super::super::super::spec::SpawnError;
use super::params::InstallParams;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::{
    allocate_kernel_stack, allocate_user_stack, setup_initial_user_context,
};
use crate::process::core::inbox_name::InboxName;
use crate::process::core::{create_installing, ProcessState};
use crate::services::registry::{adopt_endpoint, register_endpoint, required_caps};

pub(crate) fn run(params: &InstallParams<'_>) -> Result<u32, SpawnError> {
    super::trace::trace(params.name, b"install enter");
    if params.elf.is_empty() {
        return Err(SpawnError::FeatureDisabled);
    }
    /*
     * The name is checked before anything is registered under it. Failing
     * after the inbox and the endpoint exist would leave an unowned endpoint
     * and a process nobody will schedule, with no path that takes them back.
     */
    if InboxName::new(params.reply_inbox).is_none() {
        return Err(SpawnError::InboxName);
    }
    crate::services::registry::claim_reply_name(params.reply_inbox, params.reply_port)
        .map_err(|_| super::trace::collided(params.name))?;
    let (pid, parent) = match create_installing(
        params.name,
        ProcessState::Ready,
        super::priority::for_capsule(params.name),
        0,
        params.on_behalf_of,
    ) {
        Ok(entered) => entered,
        Err(_) => {
            forget_reply(params.reply_inbox);
            return Err(SpawnError::ProcessCreation);
        }
    };
    params.trace.mark(Phase::ProcessCreated);
    let named = crate::process::with_process(pid, |pcb| pcb.set_reply_inbox(params.reply_inbox));
    if named != Some(true) {
        forget_reply(params.reply_inbox);
        crate::process::exit::teardown(pid, SPAWN_FAILED, false);
        let refused = named.map_or(SpawnError::ProcessCreation, |_| SpawnError::InboxName);
        return super::settle::settle(pid, Err(refused));
    }
    /*
     * From here the process exists and holds the reply inbox. A step that
     * fails tears it down as an exit does, which gives back its address
     * space, its endpoints and the reply slot; left standing, the next spawn
     * under this name collides on the slot (a Settings window that could not
     * get memory once could then never open again).
     */
    let outcome = match finish(params, pid, parent) {
        Ok(()) => Ok(pid),
        Err(e) => {
            /*
             * A kill tears the process down under the spawn, and the step it
             * broke then fails on its own terms (an endpoint already gone,
             * an address space taken). Say what happened, read before this
             * spawn teardown makes every process here look ended.
             */
            let e = if super::settle::ended(pid) { SpawnError::Killed } else { e };
            crate::process::exit::teardown(pid, SPAWN_FAILED, false);
            Err(e)
        }
    };
    /*
     * The process may have been killed at any step above, and the steps
     * after the kill published into a zombie. `settle` takes those back and
     * only then lets finalize free the pid.
     */
    super::settle::settle(pid, outcome)
}

/// The exit status a spawn that failed half way is torn down with.
const SPAWN_FAILED: i32 = -1;

/* The reply endpoint and inbox registered unowned, before a pid existed. */
fn forget_reply(reply_inbox: &str) {
    let _ = crate::services::registry::release_reply_name(reply_inbox, 0);
}

fn finish(params: &InstallParams<'_>, pid: u32, parent: u32) -> Result<(), SpawnError> {
    /*
     * The reply inbox was registered unowned above, as its name is needed
     * before a pid exists. Claim it now: an unowned inbox any capsule may
     * write into lets a forged reply into another flow. Ask the place after,
     * so a refusal leaves the name to the pid, whose teardown releases it.
     */
    adopt_endpoint(params.reply_inbox, pid, Capability::IPC.bit())
        .map_err(|_| SpawnError::EndpointCollision)?;
    super::place::kept(params.on_behalf_of).and(super::parent_live::live(pid, parent))?;
    super::own_inboxes::register(pid, params.stdio)?;
    let entry = super::load_elf_into_pid::load_elf_into_pid(params.elf, pid, params.debug_tag)?;
    params.trace.mark(Phase::ImageLoaded);
    let caps = params.caps_bits;
    let taken = super::install_caps::install_caps(pid, caps, params.caps_envelope, &params.mask())?;
    let _kernel_stack = allocate_kernel_stack(pid).map_err(|_| SpawnError::AddressSpace)?;
    let user_rsp = allocate_user_stack(pid).map_err(|_| SpawnError::AddressSpace)?;
    // Not a failure when absent: the libc of the capsule then reads by syscall.
    if let Some(asid) = crate::memory::paging::manager::lookup_asid_for_process(pid) {
        let _ = crate::sys::clock::page::map_into(asid);
    }
    setup_initial_user_context(pid, entry, user_rsp).map_err(|_| SpawnError::AddressSpace)?;
    let service_caps = required_caps(params.name, Capability::IPC.bit());
    register_endpoint(params.name, params.service_port, pid, service_caps).map_err(|e| {
        let asked = crate::services::registry::owner_caps(params.name, service_caps);
        super::trace::refused(params.name, e, asked, caps)
    })?;
    super::spawn_log::emit(params.name, pid, caps, entry);
    /* Only the record can fail, for a pid gone. The process gets it, its arguments, a
     * terminal run its request and private mark, a tool its mark and root, before it runs. */
    params.gate.record(pid);
    super::tool_finish::mark(&params.start, pid)?;
    super::admit::admit(params, pid);
    params.trace.mark(Phase::Installed);
    // Handed over before the pid is queued, so its first syscall finds it.
    params.trace.queued(pid);
    super::install_caps::deny_lines(pid, taken);
    crate::sched::add_to_run_queue(pid);
    crate::sys::bench::mark_named(b"capsule_runqueue_ok", params.name.as_bytes());
    super::trace::trace(params.name, b"runqueue ok");
    Ok(())
}
