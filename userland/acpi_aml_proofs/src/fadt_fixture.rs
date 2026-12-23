// NONOS Operating System (AGPL-3.0-or-later)
//! FADT bytes for the decoder proofs: a builder that writes fields at
//! their offsets and seals the checksum, and a Gemini Lake revision 6 FADT
//! with every register block a laptop of that class declares.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::hw::fadt_decode::{off, FLAG_RESET_REG_SUP};
use crate::arch::x86_64::acpi::hw::gas::Gas;

pub struct FadtBuilder(pub Vec<u8>);

impl FadtBuilder {
    pub fn new(len: usize) -> Self {
        let mut t = alloc::vec![0u8; len];
        t[0..4].copy_from_slice(b"FACP");
        t[4..8].copy_from_slice(&(len as u32).to_le_bytes());
        t[8] = if len >= 244 { 6 } else { 1 };
        Self(t)
    }
    pub fn u8(mut self, at: usize, v: u8) -> Self {
        self.0[at] = v;
        self
    }
    pub fn u16(mut self, at: usize, v: u16) -> Self {
        self.0[at..at + 2].copy_from_slice(&v.to_le_bytes());
        self
    }
    pub fn u32(mut self, at: usize, v: u32) -> Self {
        self.0[at..at + 4].copy_from_slice(&v.to_le_bytes());
        self
    }
    pub fn u64(mut self, at: usize, v: u64) -> Self {
        self.0[at..at + 8].copy_from_slice(&v.to_le_bytes());
        self
    }
    pub fn gas(mut self, at: usize, g: Gas) -> Self {
        self.0[at] = g.space;
        self.0[at + 1] = g.bit_width;
        self.0[at + 2] = g.bit_offset;
        self.0[at + 3] = g.access_size;
        self.0[at + 4..at + 12].copy_from_slice(&g.address.to_le_bytes());
        self
    }
    pub fn sealed(mut self) -> Vec<u8> {
        self.0[9] = 0;
        let sum = self.0.iter().fold(0u8, |a, &b| a.wrapping_add(b));
        self.0[9] = 0u8.wrapping_sub(sum);
        self.0
    }
}

/// A Gemini Lake (Celeron N4120, HP 15s-fq0xxx class) FADT, revision 6:
/// PM1a at 0x400/0x404, PM timer 0x408, GPE0 0x420 (32 bytes), reset
/// register 0xCF9 = 0x06, RESET_REG_SUP set, X_ blocks filled in.
pub fn gemini_lake_fadt() -> Vec<u8> {
    FadtBuilder::new(276)
        .u32(off::DSDT, 0x7AB3_6000)
        .u64(off::X_DSDT, 0x7AB3_6000)
        .u8(off::PM_PROFILE, 2)
        .u16(off::SCI_INT, 9)
        .u32(off::SMI_CMD, 0xB2)
        .u8(off::ACPI_ENABLE, 0xA0)
        .u8(off::ACPI_DISABLE, 0xA1)
        .u32(off::PM1A_EVT_BLK, 0x400)
        .u32(off::PM1A_CNT_BLK, 0x404)
        .u32(off::PM_TMR_BLK, 0x408)
        .u32(off::GPE0_BLK, 0x420)
        .u8(off::PM1_EVT_LEN, 4)
        .u8(off::PM1_CNT_LEN, 2)
        .u8(off::PM_TMR_LEN, 4)
        .u8(off::GPE0_BLK_LEN, 0x20)
        .u16(off::IAPC_BOOT_ARCH, 0x0003)
        .u32(off::FLAGS, 0x0003_04A5 | FLAG_RESET_REG_SUP)
        .gas(off::RESET_REG, Gas::io(0xCF9, 1))
        .u8(off::RESET_VALUE, 0x06)
        .gas(
            off::X_PM1A_EVT_BLK,
            Gas { space: 1, bit_width: 32, bit_offset: 0, access_size: 2, address: 0x400 },
        )
        .gas(
            off::X_PM1A_CNT_BLK,
            Gas { space: 1, bit_width: 16, bit_offset: 0, access_size: 2, address: 0x404 },
        )
        .gas(
            off::X_PM_TMR_BLK,
            Gas { space: 1, bit_width: 32, bit_offset: 0, access_size: 3, address: 0x408 },
        )
        .gas(
            off::X_GPE0_BLK,
            Gas { space: 1, bit_width: 0, bit_offset: 0, access_size: 1, address: 0x420 },
        )
        .sealed()
}
