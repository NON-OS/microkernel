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

//! Handoff constants: `HANDOFF_MAGIC`, `HANDOFF_VERSION`, the command
//! line limit with its check and truncation, and the `flags` bits the
//! loader sets (W^X, NXE, SMEP, SMAP, UMIP and more).

pub const HANDOFF_MAGIC: u32 = 0x4E_4F_4E_4F;
pub const HANDOFF_VERSION: u16 = 3;
pub const MAX_CMDLINE_LEN: usize = 4096;

pub fn validate_cmdline_len(len: usize) -> bool {
    len <= MAX_CMDLINE_LEN
}

pub fn truncate_cmdline(cmdline: &str) -> &str {
    if cmdline.len() <= MAX_CMDLINE_LEN {
        cmdline
    } else {
        &cmdline[..MAX_CMDLINE_LEN]
    }
}

pub mod flags {
    pub const WX: u64 = 1 << 0;
    pub const NXE: u64 = 1 << 1;
    pub const SMEP: u64 = 1 << 2;
    pub const SMAP: u64 = 1 << 3;
    pub const UMIP: u64 = 1 << 4;
    pub const IDMAP_PRESERVED: u64 = 1 << 5;
    pub const FB_AVAILABLE: u64 = 1 << 6;
    pub const ACPI_AVAILABLE: u64 = 1 << 7;
    pub const TPM_MEASURED: u64 = 1 << 8;
    pub const SECURE_BOOT: u64 = 1 << 9;
    pub const ZK_ATTESTED: u64 = 1 << 10;
    /*
     * The boot menu "Install NONOS": the loader verified and attested this
     * kernel as for a Standard boot, and init starts the installer first.
     */
    pub const INSTALL_REQUESTED: u64 = 1 << 11;
    /* The boot profile chosen in the menu; Standard sets none. */
    pub const PROFILE_HARDENED: u64 = 1 << 12;
    pub const PROFILE_SAFE: u64 = 1 << 13;
    pub const PROFILE_AIR_GAPPED: u64 = 1 << 14;
    pub const PROFILE_RECOVERY: u64 = 1 << 15;
    /* No framebuffer, and fb.pixel_format says why (refusal.rs); never with FB. */
    pub const FB_REFUSED: u64 = 1 << 16;
    /* The "DMA protection off" setting of the boot menu: full memory access to
     * devices when no IOMMU is in service. Set only by the loader. */
    pub const DMA_CONSENT: u64 = 1 << 17;
    /* The handed-over seed holds EFI_RNG_PROTOCOL output: the firmware
     * generator answered when the loader drew it. Without it the seed is
     * mixed in and never counted (crypto::util::rng::entropy::vouched). */
    pub const RNG_FIRMWARE: u64 = 1 << 18;
    /* `BootHandoffV1::dma` holds the DMA state at the jump (dma.rs). */
    pub const DMA_HANDOFF: u64 = 1 << 19;

    pub use super::super::flag_names::flag_names;
}

pub mod pixel_format {
    pub const RGB: u32 = 0;
    pub const BGR: u32 = 1;
    pub const RGBX: u32 = 2;
    pub const BGRX: u32 = 3;
    /// 10 bits a channel in a 32-bit word, red in 29:20, green 19:10, blue
    /// 9:0: an Apple panel left at depth 30.
    pub const XRGB2101010: u32 = 4;
}
