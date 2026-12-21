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

use super::bounds::Artifact;
use super::copied::Copied;
use super::copy::read_blob;
use super::errno::load_errno;
use super::hold::hold;
use super::parent;
use super::request::CapsuleLoadRequest;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{load_capsule_from_vfs, CapsuleArtifacts};
use crate::security::local_build::start_check::check;
use crate::security::local_build::start_rule::Form;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_PERM};

// Load and spawn a capsule whose artifacts were read from the store by the
// installer and passed in by pointer. Returns the new pid or a negative errno.
// The service name and endpoints come from the signed manifest; every
// signature, manifest, and attestation check lives behind load_capsule_from_vfs.
pub fn sys_capsule_load(req_ptr: u64) -> i64 {
    match run(req_ptr) {
        Ok(pid) => pid,
        Err(errno) => errno,
    }
}

fn run(req_ptr: u64) -> Result<i64, i64> {
    starts_children()?;
    let size = core::mem::size_of::<CapsuleLoadRequest>();
    if crate::usercopy::validate_user_read(req_ptr, size).is_err() {
        return Err(ERRNO_FAULT);
    }
    let req: CapsuleLoadRequest =
        crate::usercopy::read_user_value(req_ptr).map_err(|_| ERRNO_FAULT)?;
    // The installer stages in frames (ADR 0004, the first release, behind
    // nonos-staged-load); every other caller keeps the copy to the heap.
    #[cfg(feature = "nonos-staged-load")]
    {
        let caller = crate::process::current_pid().ok_or(ERRNO_PERM)?;
        if crate::process::caps::has(caller, Capability::SpawnBroker.bit()) {
            return super::staged::run(&req);
        }
    }
    // The parent the load is attributed to, under the start rule (parent.rs),
    // before anything is held or copied.
    let attested = parent::before_copies(req.on_behalf_of)?;
    // Held until the spawn returns, as the copies are; the records first,
    // so a refused one costs no copy of the image.
    let _held = hold(&[
        (Artifact::Cert, req.cert_len),
        (Artifact::Manifest, req.manifest_len),
        (Artifact::Trailer, req.trailer_len),
        (Artifact::Args, req.args_len),
        (Artifact::Elf, req.elf_len),
    ])?;
    let cert = read_blob(Artifact::Cert, req.cert_ptr, req.cert_len)?;
    let manifest = read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?;
    let trailer = read_blob(Artifact::Trailer, req.trailer_ptr, req.trailer_len)?;
    let args = if req.args_len == 0 {
        Copied::empty()
    } else {
        read_blob(Artifact::Args, req.args_ptr, req.args_len)?
    };
    let elf = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    // Off the shelf only now: the copy of the image was the last yield.
    let (cert, manifest, trailer) = (cert.take()?, manifest.take()?, trailer.take()?);
    let (args, elf) = (args.take()?, elf.take()?);
    let artifacts = CapsuleArtifacts { elf, cert, manifest, trailer };
    let on_behalf_of = parent::after_copies(req.on_behalf_of, attested)?;
    let pid = load_capsule_from_vfs(artifacts, req.requested_caps, &args, on_behalf_of)
        .map_err(load_errno)?;
    Ok(i64::from(pid))
}

/*
 * The table admits any caller with CoreExec, IPC and Memory, which every
 * application holds, and the ABI cannot publish an all-of with an any-of. So
 * the handler asks the rest itself: the installer, which may name the new
 * capsule parent (SpawnBroker), or a program allowed to start children of
 * its own (ProcessSpawn). A capsule with neither starts nothing, whatever
 * signed bytes it can read.
 */
fn starts_children() -> Result<(), i64> {
    let caller = crate::process::current_pid().ok_or(ERRNO_PERM)?;
    let may = Capability::SpawnBroker.bit() | Capability::ProcessSpawn.bit();
    if crate::process::caps::bits(caller).is_some_and(|held| held & may != 0) {
        // The start rule, on the process of the caller (start_check.rs).
        return check(Form::Load, crate::process::current_process_id()).map_err(|_| ERRNO_PERM);
    }
    let line = alloc::format!(
        "[CAP-DENY] capsule load: pid={caller} holds neither SpawnBroker nor ProcessSpawn"
    );
    crate::sys::serial::println(line.as_bytes());
    Err(ERRNO_PERM)
}
