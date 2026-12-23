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

//! A claim refused for a PCI function the boot DMA pass kept out of every
//! domain, or one whose requester id, aliases or group reach such a
//! function (boot_blocked_rule.rs).

use super::boot_blocked_rule::claim_refused;
use crate::hardware::broker::pci_index;

pub(super) fn boot_blocked(device_id: u64) -> bool {
    if !any_blocked() {
        return false;
    }
    let Some(h) = pci_index::lookup(device_id) else { return false };
    let a = h.address;
    let own = (a.segment, a.bus, (a.device << 3) | (a.function & 7));
    let r = crate::drivers::pci::vmd::dma_requester(a);
    let requester = (r.segment, r.bus, (r.device << 3) | (r.function & 7));
    let (aliases, group) = crate::hardware::broker::confine::reach_places(device_id);
    let chipset = crate::boot::handoff::chipset_bridge;
    let Some((segment, bus, devfn)) =
        claim_refused((own, requester), &aliases, &group, blocked, chipset)
    else {
        return false;
    };
    let mut line = crate::sys::serial::Line::new();
    line.str(b"[BROKER] claim refused: reaches ").hex(u64::from(segment)).str(b":");
    line.hex(u64::from(bus)).str(b":").hex(u64::from(devfn >> 3)).str(b".");
    line.hex(u64::from(devfn & 7)).str(b", kept out by the boot DMA pass").end();
    true
}

#[cfg(target_arch = "x86_64")]
fn blocked(key: (u16, u8, u8)) -> bool {
    crate::arch::x86_64::dma_pass::kept::blocked(key)
}

#[cfg(target_arch = "x86_64")]
fn any_blocked() -> bool {
    crate::arch::x86_64::dma_pass::kept::any_blocked()
}

#[cfg(not(target_arch = "x86_64"))]
fn blocked(_: (u16, u8, u8)) -> bool {
    false
}

#[cfg(not(target_arch = "x86_64"))]
fn any_blocked() -> bool {
    false
}
