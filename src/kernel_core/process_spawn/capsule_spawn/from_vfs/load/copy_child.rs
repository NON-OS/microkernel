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

//! `MkProcSpawn` copy form (A1.1): a process starts a copy of itself from
//! its ELF alone, with no certificate, manifest or trailer.
//!
//! The kernel measures the ELF as the spawn gate measures one, finds the
//! admission the gate proved for that measurement this boot
//! (admitted_copies), and admits the copy only when it is the caller
//! program: the attested measurement of the caller is that same one, read
//! once from the registry by the maker of its verdict (`Admitted::of_parent`),
//! which runs the copy under the authority of the caller. The copy holds
//! what its program was installed with inside what the caller holds, as its
//! own bound, and is recorded under the namespace of the caller, IPC peers and
//! authority. A caller that registers its service is refused: a copy that
//! answers the service is not served yet. At most MAX_LIVE_COPIES copies of
//! one program are alive at once (copy_rule.rs); the next is EAGAIN.

use alloc::string::String;
use core::sync::atomic::{AtomicU64, Ordering};

use super::super::error::LoadError;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::admitted_copies as copies;
use crate::kernel_core::process_spawn::capsule_spawn::{
    spawn_copy_install, AttestedParent, CopyParams,
};
use crate::security::capsule_attest::{Admitted, MeasuredImage};

pub(crate) fn spawn_copy_child(
    elf: &[u8],
    args: &[u8],
    stdio: crate::process::stdio_route::Routes,
) -> Result<u32, LoadError> {
    let caller = crate::process::current_pid().ok_or(LoadError::BeyondParent)?;
    let parent = AttestedParent::own_process().ok_or(LoadError::BeyondParent)?;
    let hold = super::child_limits::check(parent.pid())?;
    let parent = parent.placed(hold.placed());
    if elf.is_empty() {
        return Err(LoadError::EmptyImage);
    }
    let image = MeasuredImage::of(elf);
    let measured = *image.digest();
    let (attested, verdict) =
        Admitted::of_parent(&image, parent.pid()).ok_or(LoadError::NotAdmittedCopy)?;
    let holds = crate::process::caps::bits(caller).ok_or(LoadError::BeyondParent)?;
    let facts = copies::Parent {
        measured: attested.measurement,
        holds,
        registers_service: holds & Capability::RegisterService.bit() != 0,
        copies_alive: copies::live_copies(&measured),
    };
    let found = copies::find(&image);
    let admission = found.as_ref().map(|a| (a.installed, a.required));
    let grant = copies::admit_copy(&facts, &measured, admission).map_err(|r| refused(caller, r))?;
    if grant.endpoint {
        return Err(LoadError::CopyEndpoint);
    }
    let admitted = found.ok_or(LoadError::NotAdmittedCopy)?;
    let verdict = verdict.ok_or(LoadError::NotAdmittedCopy)?;
    let name = label(&measured);
    let params = CopyParams {
        name: &name,
        caps: grant.caps,
        namespace_hash: admitted.namespace_hash,
        tool_namespace: admitted.tool_namespace,
        tree: admitted.tree,
        ipc_peers: admitted.ipc_peers,
        argv: super::child::exact_argv(args)?,
        stdio,
        parent,
    };
    // The authoritative count: a slot taken under the same lock as the count,
    // held until the spawn returns, so concurrent copies cannot overrun it.
    let _slot = copies::take(&measured).ok_or(LoadError::Limit)?;
    spawn_copy_install(&image, &verdict, &params).map_err(LoadError::Spawn)
}

fn refused(caller: u32, r: copies::Refused) -> LoadError {
    let line = alloc::format!("[CAP-DENY] copy: parent pid={caller} refused: {}", r.reason());
    crate::sys::serial::println(line.as_bytes());
    match r {
        copies::Refused::MissingCap => LoadError::BeyondParent,
        // As every spawn bound refuses: EAGAIN, the caller may try again
        // once a copy has ended.
        copies::Refused::Limit => LoadError::Limit,
        copies::Refused::Unknown | copies::Refused::NotSelf => LoadError::NotAdmittedCopy,
    }
}

/// `copy.<measurement prefix>.<n>`: a label only, as a local build is.
fn label(measured: &[u8; 32]) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let mut name = String::from(copies::COPY_PREFIX);
    for b in &measured[..8] {
        let _ = core::fmt::Write::write_fmt(&mut name, format_args!("{b:02x}"));
    }
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let _ = core::fmt::Write::write_fmt(&mut name, format_args!(".{n}"));
    name
}
