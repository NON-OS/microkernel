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

//! The registers of the t8110 DART (`apple,t8110-dart`), as Linux driver names
//! them (drivers/iommu/apple-dart.c, torvalds/linux master). Offsets are
//! from the window of the DART as the device tree gives it.

pub const PARAMS3: u64 = 0x08;
pub const PARAMS4: u64 = 0x0c;
pub const TLB_CMD: u64 = 0x80;
pub const ERROR: u64 = 0x100;
pub const ERROR_MASK: u64 = 0x104;
pub const ERROR_ADDR_LO: u64 = 0x170;
pub const ERROR_ADDR_HI: u64 = 0x174;
pub const PROTECT: u64 = 0x200;
pub const ENABLE_STREAMS: u64 = 0xc00;
pub const TCR: u64 = 0x1000;
pub const TTBR: u64 = 0x1400;

pub const TLB_CMD_BUSY: u32 = 1 << 31;
pub const TLB_CMD_FLUSH_SID: u32 = 1 << 8;
pub const ERROR_FLAG: u32 = 1 << 31;
/// PROTECT bit 0: TTBRs and TCRs locked until reset by firmware.
pub const PROTECT_TTBR_TCR: u32 = 1 << 0;
pub const TCR_FOUR_LEVEL: u32 = 1 << 3;
pub const TCR_TRANSLATE_ENABLE: u32 = 1 << 0;
pub const TTBR_VALID: u32 = 1 << 0;
/// A TTBR holds the address of the table shifted right by 14, from bit 2.
pub const TTBR_SHIFT: u32 = 14;
pub const TTBR_ADDR_FIELD_SHIFT: u32 = 2;
/// At most 256 streams (Linux DART_MAX_STREAMS).
pub const MAX_STREAMS: u32 = 256;
/// The window a DART needs: through the last TTBR of 256 streams.
pub const WINDOW_LEN: u64 = TTBR + 4 * MAX_STREAMS as u64;

pub const fn tcr(sid: u8) -> u64 {
    TCR + 4 * sid as u64
}

pub const fn ttbr(sid: u8) -> u64 {
    TTBR + 4 * sid as u64
}

/// The word of ENABLE_STREAMS that holds `sid` bit.
pub const fn enable_word(word: u32) -> u64 {
    ENABLE_STREAMS + 4 * word as u64
}

pub const fn tlb_flush(sid: u8) -> u32 {
    TLB_CMD_FLUSH_SID | sid as u32
}

/// The stream and code of an ERROR value, when its flag is set.
pub const fn error(value: u32) -> Option<(u8, u16)> {
    if value & ERROR_FLAG == 0 {
        return None;
    }
    Some((((value >> 20) & 0xff) as u8, (value & 0x7fff) as u16))
}
