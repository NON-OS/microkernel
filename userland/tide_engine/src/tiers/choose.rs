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
//! A class chosen from the free memory of the machine, or refused: Tide serves
//! no set it cannot fit, rather than paging one.

use super::{Class, Mode, CLASSES, RESERVE_MIB};
use crate::catalogue::MODELS;

/// Why no class, or not this one, is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Less free memory than the smallest class takes.
    TooSmall { free_mib: u64, least_mib: u64 },
    /// The class needs more than the machine has free.
    NoRoom { need_mib: u64, free_mib: u64 },
    /// A member the model set does not name.
    Unknown(&'static str),
}

/// A tier files together, in MiB rounded up; None if the model set has
/// no such tier.
pub fn model_mib(tier: &str) -> Option<u64> {
    let mut files = MODELS.iter().filter(|e| e.tier == tier).peekable();
    files.peek()?;
    Some(files.map(|e| e.bytes).sum::<u64>().div_ceil(1 << 20))
}

impl Class {
    /// What the class holds in memory, the reserve included: its held
    /// models, its windows and its resident caches.
    pub fn need_mib(&self) -> Result<u64, Refusal> {
        let mut need = RESERVE_MIB + self.agents_resident as u64 * self.kv_mib;
        for m in self.members {
            need += match m.mode {
                Mode::Held => model_mib(m.tier).ok_or(Refusal::Unknown(m.tier))?,
                Mode::Streamed { window_mib } => window_mib,
            };
        }
        Ok(need)
    }

    /// Whether the class fits a machine with `free_mib` free.
    pub fn fits(&self, free_mib: u64) -> Result<(), Refusal> {
        let need_mib = self.need_mib()?;
        if need_mib > free_mib {
            return Err(Refusal::NoRoom { need_mib, free_mib });
        }
        Ok(())
    }
}

/// The largest class a machine with `free_mib` free reaches, checked to fit.
pub fn choose(free_mib: u64) -> Result<&'static Class, Refusal> {
    let least_mib = CLASSES[0].free_mib;
    let class = CLASSES
        .iter()
        .rev()
        .find(|c| c.free_mib <= free_mib)
        .ok_or(Refusal::TooSmall { free_mib, least_mib })?;
    class.fits(free_mib)?;
    Ok(class)
}
