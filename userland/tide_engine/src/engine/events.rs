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
//! The records of the engine in the NONOS event log beside `engine_stats`
//! (abi/event_log.toml): `engine_wave`, one per wave, whose tokens over
//! waves is the tokens per wave the Tide gates measure, and
//! `engine_replay`, one per inference record re-run here, whose matched
//! share is the determinism rate. Bodies are their fields in order,
//! little-endian, no padding.

use super::verdict::Verdict;
use alloc::vec::Vec;

pub const WAVE_KIND: u16 = 0x0402;
pub const REPLAY_KIND: u16 = 0x0403;

/// A wave the engine ran: its number, the sessions that rode it, the rows
/// it computed and the tokens it made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaveDone {
    pub wave: u64,
    pub sessions: u32,
    pub rows: u32,
    pub tokens: u32,
}

impl WaveDone {
    pub fn body(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(20);
        b.extend_from_slice(&self.wave.to_le_bytes());
        for v in [self.sessions, self.rows, self.tokens] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b
    }
}

/// An inference record re-run: its digest, the class and kernel set that
/// re-ran it, the length of its output, and the verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Replayed {
    pub record: [u8; 32],
    pub cpu_class: u32,
    pub kernel_set: u32,
    pub tokens: u32,
    pub verdict: Verdict,
}

impl Replayed {
    /// `matched flag, first_diverging u32`: the length of the output when it
    /// matched, else the first token that differed.
    pub fn body(&self) -> Vec<u8> {
        let first = match self.verdict {
            Verdict::Match => self.tokens,
            Verdict::Diverges(at) => (at as u32).min(self.tokens),
        };
        let mut b = Vec::with_capacity(49);
        b.extend_from_slice(&self.record);
        for v in [self.cpu_class, self.kernel_set, self.tokens] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.push((self.verdict == Verdict::Match) as u8);
        b.extend_from_slice(&first.to_le_bytes());
        b
    }
}
