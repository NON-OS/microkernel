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

//! What the loader did with device DMA before the jump to the kernel: the
//! PCI endpoints it left mastering the bus, the range the boot framebuffer
//! scans out of, and whether firmware DMA protection was in force. Present
//! when `flags::DMA_HANDOFF` is set. The same struct sits in the loader and
//! the kernel (scripts/check_handoff_mirror.py).

pub const DMA_HANDOFF_MAGIC: u32 = 0x444D_4148;
pub const MAX_DMA_MASTERS: usize = 16;

/// `DmaMaster::reason`: the function scans out the boot framebuffer.
pub const DMA_REASON_SCANOUT: u8 = 1;
/// `DmaMaster::reason`: Bus Master still read back set after the loader
/// cleared it. The loader never lists a host or ISA bridge (class 0600h or
/// 0601h) on bus 0 of segment 0 so: the kernel leaves those whatever the
/// record says, and counts no such entry under the Hardened profile.
pub const DMA_REASON_UNSTOPPED: u8 = 2;

/// `DmaMaster::reason`: the mass-storage controller the loader itself was read
/// through, which is stopped like any other. One entry at most, and none after
/// a network or USB start: with no remapping unit the kernel keeps the storage
/// slot for it alone (broker/confine/boot_disk_rule.rs).
pub const DMA_REASON_BOOT_DISK: u8 = 3;

/// `DmaHandoff::preboot`: no firmware DMA protection seen.
pub const DMA_PREBOOT_NONE: u8 = 0;
/// `DmaHandoff::preboot`: firmware DMA protection seen, and left on.
pub const DMA_PREBOOT_ON: u8 = 1;
/// `DmaHandoff::preboot`: whether it was on could not be read.
pub const DMA_PREBOOT_UNREADABLE: u8 = 2;

/// `DmaHandoff::flags`: more endpoints were left mastering than `masters`
/// holds; `count` is `MAX_DMA_MASTERS`.
pub const DMA_FLAG_OVERFLOW: u8 = 1 << 0;

/// One PCI endpoint the record names: left with Bus Master set, or the disk
/// the loader started from.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct DmaMaster {
    pub segment: u16,
    pub bus: u8,
    pub devfn: u8,
    pub reason: u8,
    pub reserved: [u8; 3],
}

/// The DMA state at the jump, in `BootHandoffV1::dma`.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DmaHandoff {
    pub magic: u32,
    pub preboot: u8,
    pub count: u8,
    pub flags: u8,
    pub reserved: u8,
    pub scanout_base: u64,
    pub scanout_len: u64,
    pub masters: [DmaMaster; MAX_DMA_MASTERS],
}

impl Default for DmaHandoff {
    fn default() -> Self {
        Self {
            magic: 0,
            preboot: 0,
            count: 0,
            flags: 0,
            reserved: 0,
            scanout_base: 0,
            scanout_len: 0,
            masters: [DmaMaster::default(); MAX_DMA_MASTERS],
        }
    }
}
