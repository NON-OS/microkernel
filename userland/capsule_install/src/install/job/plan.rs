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

//! The plan for the lit row: what is carried over, then an install plan
//! against the disk size, with toolchains when the tools gate passes
//! (adr/0024), or an update over the layout the disk has (`plan_keep.rs`).
//! Nothing touches the disk but reads. A disk that cannot take NONOS is
//! said so here, with the size it would need or the block size it has.

use alloc::string::String;

use nonos_app_skeleton::clients::vfs;
use nonos_blk_client::{KernelTools, TargetDisk};
use nonos_disk::FIRMWARE_LEFT_OUT;
use nonos_disk::{gather, plan_install, plan_update, NonosImage, Plan, ENTROPY_BYTES};
use nonos_libc::random_fill;

use super::plan_keep::keep_plan;
use super::start::describe;
use crate::install::carry::VfsSource;
use crate::install::said::say_line;
use crate::install::state::{Prepared, State};

pub(super) fn plan_for(state: &State) -> Result<Prepared, String> {
    let image = state.image.as_ref().ok_or_else(|| String::from("no image to write"))?;
    let disk = state.selected_disk().ok_or_else(|| String::from("no disk is chosen"))?;
    let none = || String::from("that disk has no working driver");
    let mut target = TargetDisk::new(disk).ok_or_else(none)?;
    if let Some(why) = disk.refusal() {
        return Err(why);
    }
    /*
     * Until the vfs has loaded the store of this boot, the programs it holds are
     * not all there to carry.
     */
    if vfs::store_settled() != Ok(true) {
        return Err(String::from("this boot's store is still loading; choose the disk again"));
    }
    let mut entropy = [0u8; ENTROPY_BYTES];
    let rc = random_fill(&mut entropy[..]);
    if rc < 0 {
        return Err(alloc::format!("the kernel gave no entropy for the identifiers (errno {rc})"));
    }
    let image = image.as_disk_image();
    if state.updating() {
        let (carried, plan) = keep_plan(target.device(), &image, entropy)?;
        let planned = plan_update(plan, &mut target, &mut KernelTools);
        say_left_out(&image, &planned.plan);
        return Ok(Prepared { target, planned, carried });
    }
    let carried = gather(&mut VfsSource::new());
    // A file a carried program reads that did not come along, the standard
    // library of an interpreter, fails the install rather than leave a
    // system whose programs cannot start.
    if let Some(lost) = carried.lost() {
        return Err(lost);
    }
    let store = carried.store.clone();
    let planned = plan_install(&image, store, entropy, &mut target, &mut KernelTools)
        .map_err(|e| describe(e, None))?;
    say_left_out(&image, &planned.plan);
    Ok(Prepared { target, planned, carried })
}

/// A package read from the medium that the boot partition would not hold
/// is said on serial; the install goes on without it.
fn say_left_out(image: &NonosImage<'_>, plan: &Plan<'_>) {
    if !image.firmware.is_empty() && !plan.carries_firmware() {
        say_line(FIRMWARE_LEFT_OUT);
    }
}
