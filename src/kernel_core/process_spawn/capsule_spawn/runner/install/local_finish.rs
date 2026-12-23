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

//! The steps of a local build's install that can fail, then the ones that
//! cannot, all before its pid is queued (local.rs).

use super::super::super::spec::SpawnError;
use super::install_caps::MaskIn;
use super::load_elf_into_pid::load_elf_into_pid;
use super::local::LocalParams;
use crate::kernel_core::process_spawn::{
    allocate_kernel_stack, allocate_user_stack, setup_initial_user_context,
};
use crate::security::capsule_attest::{Admitted, MeasuredImage};

pub(super) fn finish(
    (image, verdict): (&MeasuredImage<'_>, &Admitted),
    params: &LocalParams<'_>,
    pid: u32,
) -> Result<(), SpawnError> {
    super::own_inboxes::register(pid, params.stdio)?;
    let tag = b"[LOCAL-BUILD] elf error:";
    let entry = load_elf_into_pid((image, verdict.measurement()), pid, tag)?;
    // The grant is the bound: nothing may be granted to it later, and a call
    // outside what it holds ends it, as one of a signed capsule does. It
    // holds no token, starts no tool and has no signed namespace.
    let mask = MaskIn { holder: None, tool: None, tool_namespace: false, tree: false };
    let taken = super::install_caps::install_caps(pid, params.caps, params.caps, &mask)?;
    let _kernel_stack = allocate_kernel_stack(pid).map_err(|_| SpawnError::AddressSpace)?;
    let user_rsp = allocate_user_stack(pid).map_err(|_| SpawnError::AddressSpace)?;
    if let Some(asid) = crate::memory::paging::manager::lookup_asid_for_process(pid) {
        let _ = crate::sys::clock::page::map_into(asid);
    }
    setup_initial_user_context(pid, entry, user_rsp).map_err(|_| SpawnError::AddressSpace)?;
    // The argv the install holds, or the spawn fails (admit.rs).
    super::admit::argv_held(crate::process::set_argv(pid, params.argv.clone()))?;
    /*
     * Nothing below can fail. Attested under this machine's local-build
     * root's slot, never the vendor's, so no receipt says the project signed
     * it; no namespace is recorded, so it derives no bound machine key. Then
     * the mark and the root, then its routes, all before the
     * pid is queued.
     */
    let (measurement, caps, authority) = (*verdict.measurement(), params.caps, verdict.authority());
    crate::security::attest_registry::record_attested(pid, measurement, caps, authority);
    crate::process::mark_local_build(pid, params.root.clone());
    crate::process::mark_tool_namespace(pid, false);
    crate::process::set_stdio_routes(pid, params.stdio);
    super::install_caps::deny_lines(pid, taken);
    crate::sched::add_to_run_queue(pid);
    Ok(())
}
