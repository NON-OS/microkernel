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

//! The steps of the start of the ANS up to its enable (ans_start.rs), each
//! done, not yet, or failed; ans_up_admin.rs has those after it. The order
//! and values are those of AsahiLinux/linux at 8488d50bbc52,
//! drivers/nvme/host/apple.c (`apple_nvme_reset_work`). Unlike Linux, a
//! controller found enabled is refused, never reprogrammed.

use super::aic::Regs;
use super::ans_command::IO_DEPTH;
use super::ans_regs::*;
use super::ans_start::{Ans, Step, Why};
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;
use super::rtkit_session::Session;

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    pub(super) fn up(&mut self, step: Step, now: u64) -> Result<bool, Why> {
        if !matches!(step, Step::Cpu | Step::Rtkit) {
            self.serve_rtkit()?;
        }
        match step {
            Step::Cpu => self.start_cpu(),
            Step::Rtkit => {
                self.serve_rtkit()?;
                Ok(self.session.as_ref().is_some_and(Session::running))
            }
            Step::BootStatus => Ok(self.port.read32(BOOT_STATUS) == BOOT_OK),
            Step::Enable => self.enable(),
            Step::Ready => match self.port.read32(CSTS) {
                u32::MAX => Err(Why::NoDevice),
                s if s & CSTS_CFS != 0 => Err(Why::Fatal),
                s => {
                    self.ready = s & CSTS_RDY != 0;
                    Ok(self.ready)
                }
            },
            _ => self.admin_step(step, now),
        }
    }

    /// One message of RTKit, which speaks through every step.
    pub(super) fn serve_rtkit(&mut self) -> Result<(), Why> {
        let Some(s) = self.session.as_mut() else { return Ok(()) };
        s.poll(&mut self.memory).map(|_| ()).map_err(Why::Rtkit)
    }

    /// Halted, it is reset and started; found running, it is only woken. The
    /// first message does for both (m1n1, src/rtkit.c at 1c6e5d8914,
    /// `rtkit_boot`).
    fn start_cpu(&mut self) -> Result<bool, Why> {
        let control = self.port.cpu_control();
        if control == u32::MAX {
            return Err(Why::NoDevice);
        }
        if control & CPU_RUN == 0 {
            if !self.port.reset(true) || !self.port.reset(false) {
                return Err(Why::Reset);
            }
            self.port.set_cpu_control(CPU_RUN);
        }
        self.woken = true;
        self.session = Some(Session::wake(self.mailbox.clone()));
        Ok(true)
    }

    fn enable(&mut self) -> Result<bool, Why> {
        let (p, at) = (&self.port, self.queues.at);
        let (cap, csts) = (p.read64(CAP), p.read32(CSTS));
        if cap == u64::MAX || csts == u32::MAX {
            return Err(Why::NoDevice);
        }
        if p.read32(CC) & CC_EN != 0 || csts & CSTS_RDY != 0 {
            return Err(Why::AlreadyEnabled);
        }
        // CAP.MQES counts from 0, CAP.CSS bit 0 is the NVM command set, and
        // CAP.MPSMIN 0 is 4 KiB (NVMe 2.0, 3.1.3.1).
        let depth = cap & 0xffff >= u64::from(IO_DEPTH) - 1;
        if !depth || cap >> 37 & 1 == 0 || cap >> 48 & 0xf != 0 {
            return Err(Why::Capability);
        }
        p.write32(LINEAR_CTRL, LINEAR_EN);
        if !self.model.ioq_registers() {
            p.write32(MAX_PEND, TAGS as u32 | (TAGS as u32) << 16);
        }
        p.write32(NUM_TCBS, TAGS as u32 - 1);
        let depth = u32::from(ADMIN_DEPTH) - 1;
        p.write32(AQA, depth | depth << 16);
        p.write64(ASQ, at.admin.commands);
        p.write64(ACQ, at.admin.completions);
        p.write64(ASQ_TCB_BASE, at.admin.tcbs);
        p.write64(IOSQ_TCB_BASE, at.io.tcbs);
        p.publish();
        self.enabled = true;
        p.write32(CC, CC_ENABLE);
        Ok(true)
    }
}
