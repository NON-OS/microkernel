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

//! The registers of the Apple ANS NVMe controller, and what it is reached
//! through. The offsets past the NVMe ones, the queue depth and which chip
//! has what are from AsahiLinux/linux at 8488d50bbc52,
//! drivers/nvme/host/apple.c (the `APPLE_ANS_*` and `APPLE_NVMMU_*` names
//! and the `apple_nvme_*_hw` tables); the NVMe registers are NVMe 2.0, 3.1.3.

/// A register of the `nvme` window. Only this file makes one, each aligned to
/// its width, so a window may read and write any it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnsReg(u32);

impl AnsReg {
    pub const fn offset(self) -> u32 {
        self.0
    }
}

pub const CAP: AnsReg = AnsReg(0x00);
pub const CC: AnsReg = AnsReg(0x14);
pub const CSTS: AnsReg = AnsReg(0x1c);
pub const AQA: AnsReg = AnsReg(0x24);
pub const ASQ: AnsReg = AnsReg(0x28);
pub const ACQ: AnsReg = AnsReg(0x30);
/// Completion doorbells: the head of the admin and of the I/O ring.
pub const ACQ_DB: AnsReg = AnsReg(0x1004);
pub const IOCQ_DB: AnsReg = AnsReg(0x100c);
/// T8132: where the I/O rings are and their depths, beside the commands
/// that create them.
pub const IOQ_CMDS: AnsReg = AnsReg(0x1200);
pub const IOQ_CQES: AnsReg = AnsReg(0x1208);
pub const IOQ_SIZE: AnsReg = AnsReg(0x1210);
/// T8103: the pending commands allowed, at the offset T8132 has IOQ_SIZE.
pub const MAX_PEND: AnsReg = AnsReg(0x1210);
pub const BOOT_STATUS: AnsReg = AnsReg(0x1300);
pub const BOOT_OK: u32 = 0xde71_ce55;
/// The linear submission queue: commands sit at the index of their tag, and a
/// doorbell takes the tag.
pub const LINEAR_CTRL: AnsReg = AnsReg(0x24908);
pub const LINEAR_EN: u32 = 1;
pub const LINEAR_ASQ_DB: AnsReg = AnsReg(0x2490c);
pub const LINEAR_IOSQ_DB: AnsReg = AnsReg(0x24910);
/// The NVMMU, which bounds the DMA of each command by the TCB of its tag.
pub const NUM_TCBS: AnsReg = AnsReg(0x28100);
pub const ASQ_TCB_BASE: AnsReg = AnsReg(0x28108);
pub const IOSQ_TCB_BASE: AnsReg = AnsReg(0x28110);
pub const TCB_INVAL: AnsReg = AnsReg(0x28118);
/// Nonzero when the last TCB was not dropped. m1n1 reads it at 0x29120
/// (src/nvme.c at 1c6e5d8914): which of the two is right is not settled.
pub const TCB_STAT: AnsReg = AnsReg(0x28120);

/// CPU_CONTROL, at 0x44 of the `ans` window: the coprocessor runs.
pub const CPU_RUN: u32 = 1 << 4;

pub const CC_EN: u32 = 1;
/// CC.SHN 01b, a normal shutdown.
pub const CC_SHN_NORMAL: u32 = 1 << 14;
/// 64-byte commands, 16-byte completions, 4 KiB pages, the NVM command set.
pub const CC_ENABLE: u32 = 4 << 20 | 6 << 16 | CC_EN;
pub const CSTS_RDY: u32 = 1;
pub const CSTS_CFS: u32 = 1 << 1;
/// CSTS.SHST and its value 10b: shutdown complete.
pub const CSTS_SHST: u32 = 3 << 2;
pub const CSTS_SHST_DONE: u32 = 2 << 2;

/// Tags the controller has, shared by both rings, and the admin ring depth.
pub const TAGS: usize = 64;
pub const ADMIN_DEPTH: u16 = 2;

/// A controller driven here, which only `select` names. Each has the linear
/// queue and the NVMMU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnsModel {
    ioq_registers: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelError {
    /// t8015: no linear queue and no NVMMU, so nothing bounds a command.
    NoNvmmu,
    /// No source says how this one is driven; the M5 is one of them.
    Unknown,
}

impl AnsModel {
    pub fn select(compatible: &[u8]) -> Result<Self, ModelError> {
        match compatible {
            b"apple,t8103-nvme-ans2" | b"apple,nvme-ans2" => Ok(AnsModel { ioq_registers: false }),
            b"apple,t8132-nvme-ans2" => Ok(AnsModel { ioq_registers: true }),
            b"apple,t8015-nvme-ans2" => Err(ModelError::NoNvmmu),
            _ => Err(ModelError::Unknown),
        }
    }

    /// Whether IOQ_CMDS, IOQ_CQES and IOQ_SIZE say where the I/O rings are.
    /// The `nvme` window of these is entry 9 of the `reg` of the node, not
    /// entry 3 (m1n1, src/nvme.c at 1c6e5d8914, `nvme-secure-bar`).
    pub fn ioq_registers(self) -> bool {
        self.ioq_registers
    }
}

/// The controller and the memory shared with it, by physical address.
pub trait AnsPort {
    fn read32(&self, r: AnsReg) -> u32;
    fn write32(&self, r: AnsReg, value: u32);
    fn read64(&self, r: AnsReg) -> u64;
    fn write64(&self, r: AnsReg, value: u64);
    fn cpu_control(&self) -> u32;
    fn set_cpu_control(&self, value: u32);
    /// Hold the coprocessor in reset, or let it go. False when it failed.
    fn reset(&self, held: bool) -> bool;
    fn store(&self, pa: u64, bytes: &[u8]);
    fn load(&self, pa: u64, bytes: &mut [u8]);
    /// One aligned 16-bit read, never torn.
    fn load16(&self, pa: u64) -> u16;
    /// Every `store` before it is seen by the device before any later write.
    fn publish(&self);
    /// No later read of memory is served before the `load16` ahead of it.
    fn acquire(&self);
}
