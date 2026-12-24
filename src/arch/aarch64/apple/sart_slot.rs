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

//! One entry of the SART in its registers. It becomes live by its config
//! register, written last, and is cleared by it, written first, so no
//! half-written entry allows a range nobody asked for.

use super::aic::Regs;
use super::sart::{Entry, Sart};

impl<R: Regs> Sart<R> {
    pub(super) fn load(&self, i: usize) -> Entry {
        let (config, paddr, size) = self.version.offsets(i);
        Entry {
            config: self.regs.read(config),
            paddr: self.regs.read(paddr),
            size: size.map_or(0, |at| self.regs.read(at)),
        }
    }

    pub(super) fn store(&self, i: usize, e: Entry) {
        let (config, paddr, size) = self.version.offsets(i);
        self.regs.write(paddr, e.paddr);
        if let Some(at) = size {
            self.regs.write(at, e.size);
        }
        self.regs.write(config, e.config);
    }

    /// Clear slot `i`; whether it reads clear.
    pub(super) fn clear(&self, i: usize) -> bool {
        let (config, paddr, size) = self.version.offsets(i);
        self.regs.write(config, 0);
        self.regs.write(paddr, 0);
        if let Some(at) = size {
            self.regs.write(at, 0);
        }
        self.load(i) == Entry::default()
    }
}
