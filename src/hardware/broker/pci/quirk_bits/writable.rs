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

//! The vendor bits each kind of function may change.

use super::Ident;

const INTEL: u16 = 0x8086;
const AMD: u16 = 0x1022;
const ATI: u16 = 0x1002;

/// The bits at `offset` a driver of `id` may change, or `None` when the
/// register is not one of these.
pub(crate) fn writable(id: &Ident, offset: u32) -> Option<u16> {
    let audio = id.class == 0x04 && matches!(id.subclass, 0x01 | 0x03);
    let smbus = id.class == 0x0C && id.subclass == 0x05;
    let uhci = id.class == 0x0C && id.subclass == 0x03 && id.prog_if == 0x00;
    let ehci = id.class == 0x0C && id.subclass == 0x03 && id.prog_if == 0x20;
    match (id.vendor, offset) {
        (INTEL, 0x40) if smbus => Some(0x0005),
        (_, 0xC0) if uhci => Some(0xAFFF),
        _ if ehci => ehci_legsup(id.before, offset),
        (INTEL, 0x44) if audio => Some(0x0007),
        (INTEL, 0x48) if audio => Some(0x0040),
        (INTEL, 0x78) if audio => Some(0x0800),
        (AMD | ATI, 0x42) if audio => Some(0x0007),
        _ if id.class == 0x02 && id.pcie_cap.is_some_and(|c| offset == c as u32 + 0x28) => {
            Some(0x001F)
        }
        _ => super::xhci_route::xhci_route(id, offset),
    }
}

/// EHCI's USBLEGSUP and USBLEGCTLSTS, at the offset the controller names:
/// the OS-owned semaphore (bit 24) set, the SMI enables (5:0, 15:13) and
/// their status (31:29, cleared by a one) written. The BIOS-owned bit, the
/// capability's id and next pointer stay as they are.
fn ehci_legsup(before: [u8; 3], offset: u32) -> Option<u16> {
    const LEGSUP_ID: u8 = 0x01;
    match offset % 4 {
        _ if offset < 0x40 => None,
        2 if before[0] == LEGSUP_ID => Some(0x0100),
        0 if before[1] == LEGSUP_ID => Some(0xE03F),
        2 if before[2] == LEGSUP_ID => Some(0xE000),
        _ => None,
    }
}

/// Whether `new` differs from `current` only in the bits `mask` allows.
pub(crate) fn only(mask: u16, new: u16, current: u16) -> bool {
    (new ^ current) & !mask == 0
}

/// The bits at `offset` a driver of `id` may clear but never set. Intel HD
/// Audio's DEVC (0x78) is the PCI Express Device Control register of its
/// PCIe capability at 0x70, and bit 11 is Enable No Snoop, which the claim
/// cleared so the controller snoops every request (claim/no_snoop.rs). Set
/// again, the controller could mark its DMA no-snoop and read a stale
/// frame from memory, or leave a line the CPU then reads stale, and the
/// grant's frames are flushed when zeroed only where the platform does not
/// snoop. The driver clears it for Skylake and later and never sets it.
///
/// The USB legacy-support SMI and trap enables are the same: a driver takes
/// the controller from firmware by turning them off, and turned on they
/// would have firmware's SMM handler run on the controller's events, out of
/// the kernel's sight, at a rate the driver chose. UHCI's LEGSUP enables are
/// bits 7:0 at 0xC0; EHCI's USBLEGCTLSTS enables are bits 5:0 and 15:13 of
/// its low half, where `ehci_legsup` names it. Their status bits are written
/// with a one to clear them, so a one there turns nothing on.
pub(crate) fn clear_only(id: &Ident, offset: u32) -> u16 {
    let audio = id.class == 0x04 && matches!(id.subclass, 0x01 | 0x03);
    let uhci = id.class == 0x0C && id.subclass == 0x03 && id.prog_if == 0x00;
    let ehci = id.class == 0x0C && id.subclass == 0x03 && id.prog_if == 0x20;
    match (id.vendor, offset) {
        (INTEL, 0x78) if audio => 0x0800,
        (_, 0xC0) if uhci => 0x00FF,
        _ if ehci && ehci_legsup(id.before, offset) == Some(0xE03F) => 0xE03F,
        _ => 0,
    }
}

/// Whether a driver of `id` may write `new` over `current` at `offset`:
/// only bits `writable` names change, and none `clear_only` names turns on.
pub(crate) fn permits(id: &Ident, offset: u32, new: u16, current: u16) -> Option<bool> {
    let mask = writable(id, offset)?;
    Some(only(mask, new, current) && new & !current & clear_only(id, offset) == 0)
}
