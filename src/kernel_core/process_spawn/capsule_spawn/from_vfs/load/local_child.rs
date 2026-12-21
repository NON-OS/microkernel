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

//! `MkProcSpawn` local form: a program this machine built, started as the
//! the child of caller with no certificate and no manifest.
//!
//! In their place the kernel checks the tag of this machine (local_build) over
//! exactly the image and the caps asked for, under a local-build root the
//! person enrolled this session (local_proof.rs). To those caps it adds what
//! a person granted the image at the console (`nonos dev grant`). The sum is
//! held to `LOCAL_CEILING` and to the caller (local_build::rules), and
//! the file root to those of the caller.

use super::super::error::LoadError;
use super::local_proof::{label, proved, refused};
use crate::kernel_core::process_spawn::capsule_spawn::{
    spawn_local_install, AttestedParent, LocalParams,
};
use crate::security::capsule_attest::{Admitted, MeasuredImage};
use crate::security::local_build::rules;

pub(crate) fn spawn_local_child(
    elf: &[u8],
    trailer: &[u8],
    requested_caps: u64,
    asked_root: &str,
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
    let verdict = proved(&image, trailer, requested_caps)?;
    let held = crate::process::caps::bits(caller).ok_or(LoadError::BeyondParent)?;
    // The tag proves what the program requires; what a person granted it at
    // the console (dev_grants, checked then against the tag of its ceiling) is
    // added, and the sum is held to the same ceiling and caller as ever.
    let asked = requested_caps | crate::security::dev_grants::granted(&image);
    let caps = rules::local_admit(true, asked, held).map_err(|r| refused(caller, r))?;
    let pid = start(parent, Cleared { image: &image, verdict, caps }, asked_root, args, stdio)?;
    // The required set, which the release root pins, not the sum with grants.
    #[cfg(feature = "nonos-dev-attest")]
    crate::security::local_build::admitted::record_admitted(*verdict.measurement(), requested_caps);
    Ok(pid)
}

/// A cert-less program cleared to start: its image, the verdict of the
/// check that read that image, and the caps it is admitted with.
#[derive(Clone, Copy)]
pub(super) struct Cleared<'i> {
    pub(super) image: &'i MeasuredImage<'i>,
    pub(super) verdict: Admitted,
    pub(super) caps: u64,
}

/// Start an admitted program, local or release (release_child.rs), as the
/// child of the caller, its file root held inside the root of the caller.
pub(super) fn start(
    parent: AttestedParent,
    a: Cleared<'_>,
    asked_root: &str,
    args: &[u8],
    stdio: crate::process::stdio_route::Routes,
) -> Result<u32, LoadError> {
    // The root of the parent bounds those of the child: a parent that has ended has
    // none to give, and is refused rather than read as the whole store.
    let parent_root = crate::process::file_root(parent.pid()).ok_or(LoadError::BeyondParent)?;
    let trees = crate::security::local_build::tool_trees::trees();
    let root =
        rules::narrow_root(parent_root.as_deref(), asked_root, trees).ok_or(LoadError::FileRoot)?;
    start_at(parent, a, root, args, stdio)
}

/// Start an admitted program as the child of the caller at `root`, a root
/// already held: by `start`, or strictly by the tool form (tool_child.rs).
pub(super) fn start_at(
    parent: AttestedParent,
    a: Cleared<'_>,
    root: alloc::string::String,
    args: &[u8],
    stdio: crate::process::stdio_route::Routes,
) -> Result<u32, LoadError> {
    let Cleared { image, verdict, caps } = a;
    let name = label(verdict.measurement());
    let params = LocalParams {
        name: &name,
        caps,
        root: Some(root),
        argv: super::child::exact_argv(args)?,
        stdio,
        parent,
    };
    spawn_local_install(image, &verdict, &params).map_err(LoadError::Spawn)
}
