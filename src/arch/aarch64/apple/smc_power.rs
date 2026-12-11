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

//! Power off and restart through the SMC, as Asahi Linux does it
//! (AsahiLinux/linux, drivers/power/reset/macsmc-reboot.c): an Apple Mac
//! has no PSCI, and its watchdog can restart but not power off. Both write
//! the four-byte key MBSE twice: first a notice ("offw" or "rest"), whose
//! refusal is only noted, then the act ("off1" or "phra"), whose refusal
//! is the failure of the sequence. The value is the name as a 32-bit word, first
//! character highest, stored little-endian in the shared buffer.
//!
//! If the machine is still running `SETTLE_NS` after the act was taken,
//! the act did not work and the caller falls back. Pure: the caller puts
//! the bytes of each step in the shared buffer, sends its message and passes
//! back what the SMC answered.

use super::smc::{Inbound, Smc, SmcError};
pub use super::smc_power_types::*;

/// One write: these bytes at the start of the shared buffer, then this message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Write {
    pub shmem: [u8; 4],
    pub msg: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Notice,
    NoticeOut,
    Act,
    ActOut,
    /// The act was taken; wait `SETTLE_NS`, then fall back.
    Taken,
    Failed(SmcError),
}

pub struct Sequence {
    power: Power,
    stage: Stage,
    /// Whether the notice was refused or timed out (it is sent regardless).
    pub notice_missed: bool,
}

impl Sequence {
    pub const fn new(power: Power) -> Self {
        Sequence { power, stage: Stage::Notice, notice_missed: false }
    }

    pub const fn stage(&self) -> Stage {
        self.stage
    }

    /// The next write, when one is due.
    pub fn next(&mut self, smc: &mut Smc) -> Option<Write> {
        let (value, out) = match self.stage {
            Stage::Notice => (self.power.notice(), Stage::NoticeOut),
            Stage::Act => (self.power.act(), Stage::ActOut),
            _ => return None,
        };
        match smc.write_key(MBSE, 4) {
            Ok(msg) => {
                self.stage = out;
                Some(Write { shmem: shmem_value(value), msg })
            }
            Err(e) => {
                self.missed(e);
                None
            }
        }
    }

    /// What the SMC answered the outstanding write; a stray or a
    /// notification changes nothing.
    pub fn answered(&mut self, r: Result<Inbound, SmcError>) {
        if !matches!(self.stage, Stage::NoticeOut | Stage::ActOut) {
            return;
        }
        match r {
            Ok(Inbound::Answer { .. }) => {
                self.stage = if self.stage == Stage::NoticeOut { Stage::Act } else { Stage::Taken }
            }
            Ok(_) => {}
            Err(e) => self.missed(e),
        }
    }

    /// The outstanding write had no answer in time.
    pub fn timed_out(&mut self, smc: &mut Smc) {
        if matches!(self.stage, Stage::NoticeOut | Stage::ActOut) {
            smc.timed_out();
            self.missed(SmcError::TimedOut);
        }
    }

    fn missed(&mut self, e: SmcError) {
        match self.stage {
            Stage::Notice | Stage::NoticeOut => {
                self.notice_missed = true;
                self.stage = Stage::Act;
            }
            Stage::Act | Stage::ActOut => self.stage = Stage::Failed(e),
            _ => {}
        }
    }
}
