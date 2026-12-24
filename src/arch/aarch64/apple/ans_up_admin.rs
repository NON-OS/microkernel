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

//! The steps of the start of the ANS that send an admin command
//! (ans_start.rs): Identify of namespace 1, the I/O completion ring and the
//! I/O submission ring, in the order of AsahiLinux/linux at 8488d50bbc52,
//! drivers/nvme/host/apple.c (`apple_nvme_reset_work`). T8132 is told where
//! the I/O rings are in its registers too, once both are created.

use super::aic::Regs;
use super::ans_command::{Admin, IO_DEPTH};
use super::ans_namespace::{Namespace, IDENTIFY_BYTES};
use super::ans_regs::*;
use super::ans_start::{Ans, Step, Why};
use super::ans_start_types::ADMIN_MS;
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    /// Send the command of the step, then wait for its completion.
    pub(super) fn admin_step(&mut self, step: Step, now: u64) -> Result<bool, Why> {
        if !self.asked {
            let command = match step {
                Step::CreateIoCq => Admin::CreateIoCq { ring: self.queues.at.io.completions },
                Step::CreateIoSq => Admin::CreateIoSq { ring: self.queues.at.io.commands },
                _ => Admin::IdentifyOne { to: self.queues.at.identify },
            };
            let due = now.saturating_add(ADMIN_MS);
            self.queues.admin(&self.port, command, due).map_err(Why::Send)?;
            self.asked = true;
            return Ok(false);
        }
        let Some(done) = self.queues.poll(&self.port, now).map_err(Why::Queue)? else {
            return Ok(false);
        };
        if done.status != 0 {
            return Err(Why::Command(step, done.status));
        }
        match step {
            Step::Identify => {
                let mut page = [0; IDENTIFY_BYTES];
                self.port.load(self.queues.at.identify, &mut page);
                self.namespace = Some(Namespace::parse(&page).map_err(Why::Namespace)?);
            }
            Step::CreateIoSq if self.model.ioq_registers() => {
                let (p, io) = (&self.port, self.queues.at.io);
                let last = u32::from(IO_DEPTH) - 1;
                p.write64(IOQ_CQES, io.completions);
                p.write64(IOQ_CMDS, io.commands);
                p.write32(IOQ_SIZE, last | last << 16);
            }
            _ => {}
        }
        Ok(true)
    }
}
