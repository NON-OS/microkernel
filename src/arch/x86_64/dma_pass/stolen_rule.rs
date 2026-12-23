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

//! The stolen memory an Intel integrated display scans out of, from its
//! GGC and BDSM registers, read only for the generations listed here, by
//! the high byte of the device id as Intel's datasheets give the families:
//! the eighth to tenth (Broadwell, Skylake, Broxton, Apollo and Gemini
//! Lake, Kaby, Amber, Coffee, Comet and Cannon Lake), whose BDSM is 32 bits
//! at 0x5C, and the eleventh and twelfth (Ice, Elkhart and Jasper Lake, Tiger,
//! Rocket, Alder and Raptor Lake), whose BDSM is 64 bits at 0xC0. Broxton's
//! and Amber Lake's ids share a high byte with older parts, so they are
//! listed whole. Any other part, Cherryview among them (its GGC counts in
//! other steps), answers none, and its owner is found from its BARs alone.

const MIB: u64 = 1 << 20;

/// Where a part keeps its BDSM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bdsm {
    /// 32 bits at 0x5C.
    Low,
    /// 64 bits at 0xC0 and 0xC4.
    Wide,
}

/// The integrated display of an Intel part sits at 00:02.0 of segment 0.
pub const fn candidate(vendor: u16, class: u8, segment: u16, bus: u8, devfn: u8) -> bool {
    vendor == 0x8086 && class == 0x03 && segment == 0 && bus == 0 && devfn == 0x10
}

/// The BDSM a listed generation keeps; none for any other part.
pub const fn generation(device: u16) -> Option<Bdsm> {
    if matches!(device, 0x0A84 | 0x1A84 | 0x87C0 | 0x87CA) {
        return Some(Bdsm::Low);
    }
    match device >> 8 {
        0x16 | 0x19 | 0x59 | 0x5A | 0x31 | 0x3E | 0x9B => Some(Bdsm::Low),
        0x8A | 0x45 | 0x4E | 0x9A | 0x4C | 0x46 | 0xA7 => Some(Bdsm::Wide),
        _ => None,
    }
}

/// The size GGC's graphics memory field names: 32 MiB steps below 0xF0,
/// 4 MiB steps from there.
pub const fn size(ggc: u16) -> u64 {
    let gms = (ggc >> 8) as u64;
    if gms < 0xF0 {
        gms * 32 * MIB
    } else {
        (gms - 0xEF) * 4 * MIB
    }
}

/// Base and length from the BDSM read where the generation keeps it. Bit
/// 0 is the lock bit; any other bit below 1 MiB set refuses the window, as
/// do an empty base, an empty size, or an end that would not fit.
pub fn window(ggc: u16, bdsm: u64) -> Option<(u64, u64)> {
    let base = bdsm & !1;
    let len = size(ggc);
    let fits = base.checked_add(len).is_some();
    (base != 0 && base & (MIB - 1) == 0 && len != 0 && fits).then_some((base, len))
}
