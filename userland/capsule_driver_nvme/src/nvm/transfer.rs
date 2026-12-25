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

//! One NVM Read or Write of the data buffer, its PRPs built and its completion
//! waited on.

use super::prp::build_prp_at;
use super::queue::IoQueue;
use crate::admin::Submission;
use crate::error::NvmeResult;
use crate::regs::Regs;

impl IoQueue {
    pub(super) fn transfer(
        &mut self,
        regs: Regs,
        lba: u64,
        sectors: u32,
        write: bool,
    ) -> NvmeResult<()> {
        self.transfer_at(regs, lba, sectors, write, self.data.device_addr())
    }

    /// A transfer whose data is at device address `base`: the queue data
    /// buffer, or an IOVA the kernel lent for a read (`read_at`). A read
    /// into the queue data buffer zeroes its bytes there first.
    pub(super) fn transfer_at(
        &mut self,
        regs: Regs,
        lba: u64,
        sectors: u32,
        write: bool,
        base: u64,
    ) -> NvmeResult<()> {
        // Size the transfer by the formatted LBA size, and refuse anything that
        // would exceed the fixed DMA data buffer. Callers already bound sectors
        // by max_sectors(); this is the defensive floor against a bad count.
        let bytes = self.bytes(sectors)? as u64;
        self.settle(regs)?;
        if !write && base == self.data.device_addr() {
            // SAFETY: the data buffer is DATA_BYTES long, at least `bytes`,
            // and no command is out (settle), so the controller is not
            // moving data through it.
            unsafe { core::ptr::write_bytes(self.data.user_va() as *mut u8, 0, bytes as usize) };
        }
        let (prp1, prp2) = build_prp_at(self, base, bytes);
        let cid = self.cid;
        self.cid = self.cid.wrapping_add(1).max(1);
        let nsid = self.nsid;
        let nlb = (sectors - 1) as u16;
        self.submit(regs, Submission::nvm_rw(cid, nsid, lba, nlb, prp1, prp2, write));
        self.wait(regs, cid)
    }
}
