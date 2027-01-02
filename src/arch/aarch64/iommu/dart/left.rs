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

//! What firmware left a DART doing, read once before the driver resets it
//! (set_domains.rs): reads alone, and no mapping is kept alive. Linux reads
//! the same TCRs and TTBRs in `apple_dart_suspend` (drivers/iommu/apple-dart.c,
//! torvalds/linux master).

use super::regs::*;
use super::unit_types::DartRegs;
use super::was::Was;

/// Streams whose raw words are kept, for the kernel log.
pub const KEPT: usize = 16;

/// A stream with a TCR set or a TTBR valid, as read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub stream: u8,
    pub tcr: u32,
    /// None where its valid bit is clear.
    pub ttbr: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Left {
    pub protect: u32,
    pub streams: u32,
    translating: [u64; 4],
    bypass: [u64; 4],
    pub held: [Option<Held>; KEPT],
    /// Held streams past the first `KEPT`.
    pub more: u32,
}

impl Left {
    pub fn read<R: DartRegs>(regs: &R, streams: u32) -> Self {
        let mut left = Left {
            protect: regs.read32(PROTECT),
            streams: streams.min(MAX_STREAMS),
            translating: [0; 4],
            bypass: [0; 4],
            held: [None; KEPT],
            more: 0,
        };
        for stream in (0..left.streams).map(|s| s as u8) {
            let word = regs.read32(ttbr(stream));
            let ttbr = (word & TTBR_VALID != 0).then_some(word);
            left.see(Held { stream, tcr: regs.read32(tcr(stream)), ttbr });
        }
        left
    }

    fn see(&mut self, h: Held) {
        let (word, bit) = (usize::from(h.stream / 64), 1 << (h.stream % 64));
        if h.tcr & TCR_BYPASS_DART != 0 {
            self.bypass[word] |= bit;
        } else if h.tcr & TCR_TRANSLATE_ENABLE != 0 {
            self.translating[word] |= bit;
        }
        if h.tcr == 0 && h.ttbr.is_none() {
            return;
        }
        match self.held.iter_mut().find(|k| k.is_none()) {
            Some(free) => *free = Some(h),
            None => self.more += 1,
        }
    }

    /// What `stream` did; None for one the DART does not have.
    pub fn was(&self, stream: u8) -> Option<Was> {
        let has = |set: &[u64; 4]| set[usize::from(stream / 64)] & 1 << (stream % 64) != 0;
        if u32::from(stream) >= self.streams {
            return None;
        }
        Some(match () {
            _ if self.protect & PROTECT_TTBR_TCR != 0 => Was::Locked,
            _ if has(&self.bypass) => Was::Bypass,
            _ if has(&self.translating) => Was::Translating,
            _ => Was::Off,
        })
    }
}
