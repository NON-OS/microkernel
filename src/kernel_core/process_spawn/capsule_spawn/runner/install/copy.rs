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

//! The install of an admitted copy (from_vfs/load/copy_child.rs): local.rs
//! install without its mark or file root. No service or reply endpoint; its
//! caps are their own bound, masked with no holder and no tool; it is
//! recorded under its own measurement and its parent authority, namespace,
//! IPC peers and tool namespace. Created under the same
//! kill protocol as any spawn (settle.rs), and every record is written
//! before it is queued, so its first instruction runs under all of them.

use alloc::{string::String, sync::Arc, vec::Vec};

use super::super::super::spec::SpawnError;
use super::super::super::AttestedParent;
use super::install_caps::MaskIn;
use crate::kernel_core::process_spawn::{
    allocate_kernel_stack, allocate_user_stack, setup_initial_user_context,
};
use crate::process::core::{create_installing_copy, ProcessState};
use crate::process::stdio_route::Routes;
use crate::security::capsule_attest::{Admitted, MeasuredImage};

pub(crate) struct CopyParams<'a> {
    /// `copy.<measurement prefix>.<n>`: a label only.
    pub name: &'a str,
    /// admit_copy caps: the install of the program inside the holding of the parent.
    pub caps: u64,
    pub namespace_hash: [u8; 32],
    /// The program is of a tool namespace, and of one with a tool tree, as
    /// its admission recorded (admitted_copies).
    pub tool_namespace: bool,
    pub tree: bool,
    pub ipc_peers: Option<Arc<[String]>>,
    pub argv: Vec<String>,
    pub stdio: Routes,
    /// The calling process, never one of its threads: the child is its own.
    pub parent: AttestedParent,
}

/// Start a copy from `image`, mapped only under `verdict`, the admission
/// found for that image with the authority that proved the parent.
pub(crate) fn run(
    image: &MeasuredImage<'_>,
    verdict: &Admitted,
    params: &CopyParams<'_>,
) -> Result<u32, SpawnError> {
    if super::measured_bytes::bound(image, verdict.measurement())?.is_empty() {
        return Err(SpawnError::FeatureDisabled);
    }
    let (pid, parent) = create_installing_copy(
        params.name,
        ProcessState::Ready,
        super::priority::for_capsule(params.name),
        0,
        Some(params.parent),
    )
    .map_err(|_| SpawnError::ProcessCreation)?;
    let outcome = match super::place::kept(params.parent)
        .and_then(|()| super::parent_live::live(pid, parent))
        .and_then(|()| finish((image, verdict), params, pid))
    {
        Ok(()) => Ok(pid),
        Err(e) => {
            let e = if super::settle::ended(pid) { SpawnError::Killed } else { e };
            crate::process::exit::teardown(pid, SPAWN_FAILED, false);
            Err(e)
        }
    };
    super::settle::settle(pid, outcome)
}

/// The exit status a spawn that failed half way is torn down with.
const SPAWN_FAILED: i32 = -1;

fn finish(
    (image, verdict): (&MeasuredImage<'_>, &Admitted),
    params: &CopyParams<'_>,
    pid: u32,
) -> Result<(), SpawnError> {
    super::own_inboxes::register(pid, params.stdio)?;
    let measured = (image, verdict.measurement());
    let entry = super::load_elf_into_pid::load_elf_into_pid(measured, pid, b"[COPY] elf error:")?;
    // The grant is the bound: nothing may be granted to it later. A copy
    // holds no token and starts no tool; it is masked as its program was.
    let mask = MaskIn {
        holder: None,
        tool: None,
        tool_namespace: params.tool_namespace,
        tree: params.tree,
    };
    let taken = super::install_caps::install_caps(pid, params.caps, params.caps, &mask)?;
    let _kernel_stack = allocate_kernel_stack(pid).map_err(|_| SpawnError::AddressSpace)?;
    let user_rsp = allocate_user_stack(pid).map_err(|_| SpawnError::AddressSpace)?;
    if let Some(asid) = crate::memory::paging::manager::lookup_asid_for_process(pid) {
        let _ = crate::sys::clock::page::map_into(asid);
    }
    setup_initial_user_context(pid, entry, user_rsp).map_err(|_| SpawnError::AddressSpace)?;
    super::admit::argv_held(crate::process::set_argv(pid, params.argv.clone()))?;
    // Nothing below can fail; all of it before the pid is queued.
    let (measurement, caps, authority) = (*verdict.measurement(), params.caps, verdict.authority());
    crate::security::attest_registry::record_attested(pid, measurement, caps, authority);
    crate::security::attest_registry::record_namespace(pid, params.namespace_hash);
    crate::process::mark_tool_namespace(pid, params.tool_namespace);
    if let Some(peers) = &params.ipc_peers {
        crate::process::set_ipc_peers(pid, peers.clone());
    }
    crate::process::set_stdio_routes(pid, params.stdio);
    super::install_caps::deny_lines(pid, taken);
    crate::sched::add_to_run_queue(pid);
    Ok(())
}
