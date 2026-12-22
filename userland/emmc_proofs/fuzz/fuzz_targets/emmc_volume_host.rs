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

//! The scripted host of the emmc_volume target: its registers, the data a
//! command lands, and its clock all come from the input.

use std::cell::Cell;

use emmc_proofs::emmc::env::{Clock, DmaBuf, Log, Mmio};
use emmc_proofs::emmc::mmc::ext_csd::EXT_CSD_LEN;
use emmc_proofs::emmc::sdhci::regs::COMMAND;

/// The input, read front to back, shared by the host's registers and the
/// card's data.
pub struct Feed<'a> {
    pub src: &'a [u8],
    pub at: Cell<usize>,
    pub now: Cell<u64>,
}

impl Feed<'_> {
    fn take(&self, n: usize) -> &[u8] {
        let at = self.at.get().min(self.src.len());
        let end = at.saturating_add(n).min(self.src.len());
        self.at.set(end);
        &self.src[at..end]
    }

    fn word(&self) -> u32 {
        let mut w = [0u8; 4];
        let b = self.take(4);
        w[..b.len()].copy_from_slice(b);
        u32::from_le_bytes(w)
    }
}

/// The register window: reads from the feed; a command lands data.
pub struct Bus<'a> {
    pub feed: &'a Feed<'a>,
    pub data: DmaBuf,
}

impl Mmio for Bus<'_> {
    fn r8(&self, _off: u32) -> u8 {
        self.feed.word() as u8
    }

    fn r16(&self, _off: u32) -> u16 {
        self.feed.word() as u16
    }

    fn r32(&self, _off: u32) -> u32 {
        self.feed.word()
    }

    fn w8(&self, _off: u32, _v: u8) {}

    fn w16(&self, off: u32, _v: u16) {
        if off == COMMAND {
            let n = (self.feed.word() as usize % (EXT_CSD_LEN + 1)).min(self.data.len);
            self.data.put(0, self.feed.take(n));
        }
    }

    fn w32(&self, _off: u32, _v: u32) {}
}

/// A clock that moves on every look, so every wait ends.
pub struct Ticks<'a>(pub &'a Feed<'a>);

impl Clock for Ticks<'_> {
    fn now_ms(&self) -> u64 {
        let t = self.0.now.get().saturating_add(1);
        self.0.now.set(t);
        t
    }
}

pub struct Quiet;

impl Log for Quiet {
    fn line(&self, _text: &[u8]) {}
}
