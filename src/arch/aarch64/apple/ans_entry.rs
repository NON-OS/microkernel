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

//! What one command puts in memory for the ANS: its 64-byte submission entry
//! (NVMe 2.0, 4.2) and its 128-byte TCB, the entry of the NVMMU that says
//! which memory the command may reach and which way. The TCB layout is
//! `struct apple_nvmmu_tcb` of AsahiLinux/linux at 8488d50bbc52,
//! drivers/nvme/host/apple.c, filled as `apple_nvme_submit_cmd_t8103` does:
//! the opcode byte is 0, and the length is the low half of dword 12 (blocks
//! less one, for a read).

pub const SQE_BYTES: usize = 64;
pub const TCB_BYTES: usize = 128;

/// TCB byte 1, `dma_flags`.
const DMA_FROM_DEVICE: u8 = 1 << 0;
const DMA_TO_DEVICE: u8 = 1 << 1;

/// Every opcode this kernel puts in an entry: one of the I/O ring, then
/// those of the admin ring, which has numbers of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Opcode {
    Read,
    CreateIoSq,
    CreateIoCq,
    Identify,
}

impl Opcode {
    fn byte(self) -> u8 {
        match self {
            Opcode::Read => 0x02,
            Opcode::CreateIoSq => 0x01,
            Opcode::CreateIoCq => 0x05,
            Opcode::Identify => 0x06,
        }
    }

    /// A ring being created is memory handed over, which Linux marks as going
    /// to the device by bit 0 of its opcode (`nvme_is_write`).
    fn dma(self) -> u8 {
        match self {
            Opcode::Read | Opcode::Identify => DMA_FROM_DEVICE,
            Opcode::CreateIoSq | Opcode::CreateIoCq => DMA_TO_DEVICE,
        }
    }
}

/// The namespace a command names. There is no value for any but the first:
/// NS_02 and NS_03 belong to the Secure Enclave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Nsid {
    None,
    One,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EntryOf {
    pub opcode: Opcode,
    pub nsid: Nsid,
    pub prp1: u64,
    pub prp2: u64,
    /// Dwords 10, 11 and 12; the rest are 0.
    pub dwords: [u32; 3],
}

impl EntryOf {
    pub(super) fn sqe(&self, tag: u8) -> [u8; SQE_BYTES] {
        let mut b = [0; SQE_BYTES];
        let nsid: u32 = match self.nsid {
            Nsid::None => 0,
            Nsid::One => 1,
        };
        b[0] = self.opcode.byte();
        b[2] = tag;
        b[4..8].copy_from_slice(&nsid.to_le_bytes());
        b[24..32].copy_from_slice(&self.prp1.to_le_bytes());
        b[32..40].copy_from_slice(&self.prp2.to_le_bytes());
        for (at, d) in self.dwords.iter().enumerate() {
            b[40 + 4 * at..44 + 4 * at].copy_from_slice(&d.to_le_bytes());
        }
        b
    }

    pub(super) fn tcb(&self, tag: u8) -> [u8; TCB_BYTES] {
        let mut b = [0; TCB_BYTES];
        b[1] = self.opcode.dma();
        b[2] = tag;
        b[4..6].copy_from_slice(&(self.dwords[2] as u16).to_le_bytes());
        b[24..32].copy_from_slice(&self.prp1.to_le_bytes());
        b[32..40].copy_from_slice(&self.prp2.to_le_bytes());
        b
    }
}
