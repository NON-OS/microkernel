// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The check of leaving.rs on this machine, made before boot services end.

use uefi::prelude::*;
use uefi::proto::loaded_image::LoadedImage;
use uefi::table::boot::{BootServices, OpenProtocolAttributes, OpenProtocolParams};

use super::validate::JumpAddresses;
use crate::arch::x86_64::cpu::{five_level_paging, stack_pointer};
use crate::handoff::prepare::fatal_handoff;
use crate::paging::{Leaving, PageTable};

/// Refuse the boot, in words, when the jump to `to` through the tables at
/// `root` could not arrive.
pub fn require_way_out(st: &SystemTable<Boot>, root: u64, to: &JumpAddresses) {
    let leaving = Leaving {
        five_level: five_level_paging(),
        image: own_image(st.boot_services()).unwrap_or((0, 0)),
        stack: stack_pointer(),
        entry: to.entry,
        kernel_stack: to.stack,
        handoff: to.handoff,
    };
    // SAFETY: the walk starts at the root the loader built and follows only
    // entries it wrote there, whose tables are its own identity mapped frames.
    let entry = |table: u64, index: usize| unsafe { PageTable::from_phys(table).read_entry(index) };
    if let Err(stays) = leaving.check(&entry, root) {
        fatal_handoff(st, stays.words());
    }
}

fn own_image(bs: &BootServices) -> Option<(u64, u64)> {
    let handle = bs.image_handle();
    let params = OpenProtocolParams { handle, agent: handle, controller: None };
    // SAFETY: GetProtocol borrows the record the firmware keeps on the handle
    // of this image for as long as it runs; it is only read.
    let image = unsafe {
        bs.open_protocol::<LoadedImage>(params, OpenProtocolAttributes::GetProtocol).ok()?
    };
    let (base, size) = image.info();
    Some((base as u64, size))
}
