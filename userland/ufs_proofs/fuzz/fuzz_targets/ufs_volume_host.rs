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

//! The scripted host and device of the ufs_volume target: its registers,
//! what a doorbell lands and its clock all come from the input.

use std::cell::Cell;

use ufs_proofs::ufs::env::{Clock, DmaBuf, Log, Mmio};
use ufs_proofs::ufs::facts::hci::UTRLDBR;
use ufs_proofs::ufs::slot::layout::{Lists, RSP_AT, RSP_READ};

/// One region a bring-up is handed, owned here so the driver's writes land
/// in live memory. The bus address is only a number the device is told.
pub struct Region(pub Box<[u8]>);

impl Region {
    pub fn buf(&mut self, bus: u64) -> DmaBuf {
        DmaBuf { va: self.0.as_mut_ptr() as u64, bus, len: self.0.len() }
    }
}

/// The host and device: the input, read front to back, and a clock that
/// moves on every look so every wait ends.
pub struct Hostile<'a> {
    pub src: &'a [u8],
    pub at: Cell<usize>,
    pub now: Cell<u64>,
    pub lists: Lists,
}

impl Hostile<'_> {
    fn take(&self, n: usize) -> &[u8] {
        let at = self.at.get().min(self.src.len());
        let end = at.saturating_add(n).min(self.src.len());
        self.at.set(end);
        &self.src[at..end]
    }

    fn byte(&self) -> u8 {
        self.take(1).first().copied().unwrap_or(0)
    }

    /// A doorbell: the device writes a response and some data.
    fn complete(&self) {
        let rsp = self.take(RSP_READ);
        self.lists.ucd.put(RSP_AT, rsp);
        let n = (self.byte() as usize * 16).min(self.lists.data.len);
        let data = self.take(n);
        self.lists.data.put(0, data);
    }
}

impl Mmio for Hostile<'_> {
    fn r32(&self, _off: u32) -> u32 {
        let mut w = [0u8; 4];
        let b = self.take(4);
        w[..b.len()].copy_from_slice(b);
        u32::from_le_bytes(w)
    }

    fn w32(&self, off: u32, v: u32) {
        if off == UTRLDBR && v & 1 != 0 {
            self.complete();
        }
    }
}

impl Clock for Hostile<'_> {
    fn now_ms(&self) -> u64 {
        let t = self.now.get().saturating_add(1);
        self.now.set(t);
        t
    }
}

impl Log for Hostile<'_> {
    fn line(&self, _text: &[u8]) {}
}
