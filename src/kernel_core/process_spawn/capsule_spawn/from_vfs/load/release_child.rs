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

//! The release form of `MkProcSpawn`: an app built on another machine,
//! started as a child of the caller with no certificate and no manifest.
//!
//! In their place the kernel measures the image and folds its v5 trailer at
//! the app slot, with exactly the caps asked for and the epoch pinned to 1,
//! to a release root the person enrolled on the consent strip. That runs
//! before any of the program is mapped: the image is measured where the
//! kernel copied it, and only `start` (local_child.rs) maps it. A trailer
//! that folds to no enrolled root and one that does not fold are refused
//! alike. The caps must be the pinned ones, the console grants are added as
//! for a local build, and the sum is held to the pinned caps inside
//! `LOCAL_CEILING` and to the caps of the caller
//! (local_build::rules::release_admit), the file root to the root of the
//! caller.

use super::super::error::LoadError;
use super::local_child::{start, Admitted};
use super::local_proof::refused;
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;
use crate::security::dev_roots::{release_for, Authority};
use crate::security::local_build::rules;

pub(crate) fn spawn_release_child(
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
    let measurement = crate::security::capsule_attest::measure::measure(elf);
    let pinned = release_for(&measurement, requested_caps, trailer);
    let held = crate::process::caps::bits(caller).ok_or(LoadError::BeyondParent)?;
    let granted = crate::security::dev_grants::granted(&measurement);
    let caps = rules::release_admit(pinned.map(|(_, c)| c), requested_caps, granted, held)
        .map_err(|r| refused(caller, r))?;
    let Some((slot, _)) = pinned else {
        return Err(LoadError::NotLocalBuild);
    };
    let authority = Authority::Developer(slot);
    start(parent, Admitted { measurement, authority, caps }, elf, asked_root, args, stdio)
}
