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

//! The end of a walk that found no boot disk: every group answered
//! (boot_loop.rs), so no wait is left. Another NONOS disk is kept unless
//! the loader came through USB or read the store from the disk it named:
//! then no other disk is kept (`other_disk`), the loader copy, if any,
//! answers store reads, and the boot keeps nothing. A later walk that finds
//! the boot disk keeps it. The end is said once (settle_said.rs).

use super::backend::Backend;
use super::boot_keep::decide;
use super::booted::{from_usb, partition, store_from_boot_disk};
use super::gpt::{Extent, Places};
use super::kept::none;
use super::other_disk::{other_disk, Other};
use super::settle_said::said;
use super::BlockDeviceError;

pub(super) fn settle(
    other: Option<(Backend, Places, Option<Extent>)>,
) -> Result<Backend, BlockDeviceError> {
    let Some((b, p, t)) = other else { return Err(none()) };
    let (named, own_copy, usb) = (partition().is_some(), store_from_boot_disk(), from_usb());
    // Nothing refused and no wait: every group answered.
    let end = other_disk(named, own_copy, usb, false, false);
    said(end, [named, usb, own_copy], b);
    match end {
        Other::Keep => decide((b, p, t), false),
        /* A dead disk to every caller, so the data volume is held in RAM,
         * and the desktop says saving is off. */
        Other::Wait | Other::Leave => {
            super::disk_state::left();
            Err(BlockDeviceError::Dead)
        }
    }
}
