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
//! them (drivers/iommu/apple-dart.c, AsahiLinux/linux at 7ca6b7fb9274). Offsets are
//! from the window of the DART as the device tree gives it.

/// A register of the window of the DART. Only this file makes one, and every one
/// it makes is 4-byte aligned and ends inside WINDOW_LEN (held by a test in
/// userland/apple_proofs), so a window may read and write any `Reg` it is
/// given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Reg(u64);

impl Reg {
    pub const fn offset(self) -> u64 {
        self.0
    }
}

pub const PARAMS3: Reg = Reg(0x08);
pub const PARAMS4: Reg = Reg(0x0c);
pub const TLB_CMD: Reg = Reg(0x80);
pub const ERROR: Reg = Reg(0x100);
pub const ERROR_MASK: Reg = Reg(0x104);
pub const ERROR_ADDR_LO: Reg = Reg(0x170);
pub const ERROR_ADDR_HI: Reg = Reg(0x174);
pub const PROTECT: Reg = Reg(0x200);
const ERROR_STREAMS: u64 = 0x1c0;
const ENABLE_STREAMS: u64 = 0xc00;
const TCR: u64 = 0x1000;
const TTBR: u64 = 0x1400;

pub const TLB_CMD_BUSY: u32 = 1 << 31;
pub const TLB_CMD_FLUSH_SID: u32 = 1 << 8;
pub const ERROR_FLAG: u32 = 1 << 31;
/// PROTECT bit 0: TTBRs and TCRs locked until reset by firmware.
pub const PROTECT_TTBR_TCR: u32 = 1 << 0;
pub const TCR_FOUR_LEVEL: u32 = 1 << 3;
/// The stream goes past the DART. Read, never written.
pub const TCR_BYPASS_DART: u32 = 1 << 1;
pub const TCR_TRANSLATE_ENABLE: u32 = 1 << 0;
pub const TTBR_VALID: u32 = 1 << 0;
/// A TTBR holds the address of the table shifted right by 14, from bit 2.
pub const TTBR_SHIFT: u32 = 14;
pub const TTBR_ADDR_FIELD_SHIFT: u32 = 2;
/// At most 256 streams (Linux DART_MAX_STREAMS).
pub const MAX_STREAMS: u32 = 256;
/// The window a DART needs: through the last TTBR of 256 streams.
pub const WINDOW_LEN: u64 = TTBR + 4 * MAX_STREAMS as u64;

pub const fn tcr(sid: u8) -> Reg {
    Reg(TCR + 4 * sid as u64)
}

pub const fn ttbr(sid: u8) -> Reg {
    Reg(TTBR + 4 * sid as u64)
}

/// The word of ENABLE_STREAMS that holds streams `32 * word` to
/// `32 * word + 31`; 256 streams fill eight words, so `word` is taken
/// modulo 8.
pub const fn enable_word(word: u32) -> Reg {
    Reg(ENABLE_STREAMS + 4 * (word % 8) as u64)
}

/// The word of ERROR_STREAMS that holds the fault bits of streams `32 * word`
/// to `32 * word + 31`, cleared by ones; `word` as in `enable_word`.
pub const fn error_word(word: u32) -> Reg {
    Reg(ERROR_STREAMS + 4 * (word % 8) as u64)
}

/// Whether `r` is a stream TCR or TTBR, and those of which stream.
pub const fn stream_of(r: Reg) -> Option<(bool, u8)> {
    match r.0 {
        TCR..=0x13fc => Some((true, ((r.0 - TCR) / 4) as u8)),
        TTBR..=0x17fc => Some((false, ((r.0 - TTBR) / 4) as u8)),
        _ => None,
    }
}

pub const fn tlb_flush(sid: u8) -> u32 {
    TLB_CMD_FLUSH_SID | sid as u32
}

/// The stream and code of an ERROR value, when its flag is set. All ones is
/// what a window reads where nothing answers, and names no fault.
pub const fn error(value: u32) -> Option<(u8, u16)> {
    if value & ERROR_FLAG == 0 || value == u32::MAX {
        return None;
    }
    Some((((value >> 20) & 0xff) as u8, (value & 0x7fff) as u16))
}
