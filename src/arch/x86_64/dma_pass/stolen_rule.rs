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
//! GGC and BDSM registers. Only parts of the eighth generation on, whose GGC
//! keeps the size in bits 15:8, are read; an older part answers none and
//! its owner is found from its aperture BAR, where firmware's framebuffer
//! lies on those parts.

const MIB: u64 = 1 << 20;

/// The integrated display of an Intel part sits at 00:02.0 of segment 0.
pub const fn candidate(vendor: u16, class: u8, segment: u16, bus: u8, devfn: u8) -> bool {
    vendor == 0x8086 && class == 0x03 && segment == 0 && bus == 0 && devfn == 0x10
}

/// Parts before the eighth generation, by the high byte of their id.
pub const fn before_gen8(device: u16) -> bool {
    matches!(device >> 8, 0x00 | 0x01 | 0x04 | 0x0A | 0x0C | 0x0D | 0x0F)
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

/// Base and length: the 64-bit BDSM of the eleventh generation on when it
/// holds a base, the 32-bit one before; none when either is empty, the base
/// is not 1 MiB aligned in its low bits, or the end would not fit.
pub fn window(device: u16, ggc: u16, bdsm32: u32, bdsm64: u64) -> Option<(u64, u64)> {
    if before_gen8(device) {
        return None;
    }
    let wide = bdsm64 & !(MIB - 1);
    let base = if wide != 0 { wide } else { u64::from(bdsm32) & 0xFFF0_0000 };
    let len = size(ggc);
    (base != 0 && len != 0 && base.checked_add(len).is_some()).then_some((base, len))
}
