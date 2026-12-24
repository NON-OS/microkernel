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

//! The memory the RTKit of the ANS asks for, given through the SART. A SART
//! translates nothing, so the address given is the physical one, and a
//! request that names its own address is refused, as Linux does
//! (AsahiLinux/linux at 8488d50bbc52, drivers/nvme/host/apple.c,
//! `apple_nvme_sart_dma_setup`). At stop every range is taken out of the
//! SART; its memory goes back only if that was seen to work and the
//! coprocessor is known to have stopped, else it is kept for good.

use super::aic::Regs;
use super::coproc_memory_types::{DmaFrames, RUN, RUNS_MAX};
use super::rtkit_session_types::Buffers;
use super::sart::{Sart, SartError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Given {
    pa: u64,
    len: u64,
    /// The SART may let DMA reach it.
    allowed: bool,
}

pub struct SartMemory<R: Regs, F: DmaFrames> {
    pub sart: Sart<R>,
    pub(super) frames: F,
    given: [Option<Given>; RUNS_MAX],
    /// Why the SART last refused a range.
    pub refused: Option<SartError>,
}

impl<R: Regs, F: DmaFrames> SartMemory<R, F> {
    pub fn new(sart: Sart<R>, frames: F) -> Self {
        SartMemory { sart, frames, given: [None; RUNS_MAX], refused: None }
    }

    pub fn frames(&self) -> &F {
        &self.frames
    }

    /// Take every range out of the SART and give its memory back when that
    /// is safe. How many were kept.
    pub(super) fn stop(&mut self, asleep: bool) -> usize {
        for slot in self.given.iter_mut() {
            let Some(g) = slot else { continue };
            if g.allowed {
                match self.sart.remove(g.pa, g.len) {
                    Ok(()) => g.allowed = false,
                    Err(e) => self.refused = Some(e),
                }
            }
            if !g.allowed && asleep {
                self.frames.give_back(g.pa, g.len);
                *slot = None;
            }
        }
        self.given.iter().flatten().count()
    }
}

impl<R: Regs, F: DmaFrames> Buffers for SartMemory<R, F> {
    fn give(&mut self, _endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        if at.is_some() {
            return None;
        }
        let len = bytes.checked_next_multiple_of(RUN).filter(|&l| l > 0)?;
        let slot = self.given.iter().position(Option::is_none)?;
        let pa = self.frames.take(len)?;
        let r = self.sart.allow(pa, len);
        self.refused = r.err();
        match r {
            Ok(()) => {
                self.given[slot] = Some(Given { pa, len, allowed: true });
                Some(pa)
            }
            Err(SartError::Stuck(_)) => {
                self.given[slot] = Some(Given { pa, len, allowed: true });
                None
            }
            Err(_) => {
                self.frames.give_back(pa, len);
                None
            }
        }
    }
}
