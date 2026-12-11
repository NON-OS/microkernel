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

//! MMIO phase. Maps BAR0 (the register window on every e1000e family) into
//! the address space of the capsule at the page-rounded length the broker
//! reports. Failure, or a window shorter than the registers the bring-up
//! writes (the broker can map less than was asked), releases the device
//! claim so the broker is left clean.

use nonos_libc::{mk_device_release, slice::into::mmio_map_into, MmioMapOut};

use crate::constants::pci::{BAR_INDEX, BAR_OFFSET};
use crate::constants::regs::BAR0_MIN_BYTES;
use crate::discover::Found;

const PAGE_MASK: u64 = 0xFFF;

pub fn map(dev: Found, claim_epoch: u64) -> Result<MmioMapOut, &'static str> {
    let mut out = MmioMapOut { user_va: 0, length: 0, grant_id: 0 };
    let length = dev.bar0_size.saturating_add(PAGE_MASK) & !PAGE_MASK;
    let r = mmio_map_into(dev.device_id, claim_epoch, BAR_INDEX, 0, BAR_OFFSET, length, &mut out);
    if r < 0 || out.length < BAR0_MIN_BYTES {
        let _ = mk_device_release(dev.device_id);
        return Err(if r < 0 { "mmio map failed" } else { "BAR0 mapped short" });
    }
    Ok(out)
}
