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

//! The part of the session with the SMC that needs its shared buffer: where
//! that may lie, and what some keys are (smc_infos.rs). Pure.

use super::asc_mailbox::AscRegs;
use super::smc::Smc;
use super::smc_infos::{Asked, Infos, Turn};
use super::smc_keys::Key;
use super::smc_link::{Link, LinkError};
use super::smc_rounds::KEYS;

impl<R: AscRegs> Link<R> {
    /// The shared buffer lies in `region`, its base and length, clear of RAM.
    pub fn within(mut self, region: Option<(u64, u64)>) -> Self {
        if let Some(region) = region.filter(|r| self.memory.clear_of_ram(r.0, r.1)) {
            self.smc = Smc::only_read(region);
        }
        self
    }

    /// The address of the shared buffer, once it is known to lie in its region.
    pub fn placed(&self) -> Option<u64> {
        self.placed.then_some(self.buffer)
    }

    /// What the last step learned of a key; the shared buffer holds its
    /// words until the next step.
    pub fn asked(&mut self) -> Option<Asked> {
        self.asked.take()
    }

    /// The caller can read the shared buffer: ask what some keys are.
    pub fn ask_infos(&mut self) {
        self.ask = self.placed;
    }

    /// Ask, when the caller wants to know, after the first readings.
    pub(super) fn start_infos(&mut self) {
        if core::mem::take(&mut self.ask) {
            let silent = KEYS.into_iter().filter(|&k| self.rounds.got(k).is_none());
            self.infos = Some(Infos::of(silent.map(Key::code)));
        }
    }

    /// The turn of the questions: None once there are no more, else the
    /// message to send, if one is due.
    pub(super) fn info(&mut self, now: u64) -> Result<Option<Option<u64>>, LinkError> {
        let Some(infos) = &mut self.infos else { return Ok(None) };
        Ok(Some(match infos.turn(&mut self.smc, now).map_err(LinkError::Smc)? {
            Turn::Send(msg) => Some(msg),
            Turn::Wait => None,
            Turn::Asked(asked) => {
                self.asked = Some(asked);
                None
            }
            Turn::Done => {
                self.infos = None;
                return Ok(None);
            }
        }))
    }
}
