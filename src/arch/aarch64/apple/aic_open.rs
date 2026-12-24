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

//! Which lines of an Apple AIC are open. Reading an event masks its line and
//! the end of interrupt unmasks it, so a line masked while it is served, by
//! its handler or by a release on another CPU, needs a record of its own or
//! the end of interrupt would open it again. Linux asks the same of its line
//! state (aic_irq_eoi, irq-apple-aic.c, AsahiLinux/linux at 8488d50b).
//!
//! The caller holds one lock over a change here and the write that goes with it.

use super::aic::{Aic, Regs};
use super::aic_event::LINE_END;

const WORDS: usize = LINE_END.div_ceil(32) as usize;

pub struct OpenLines {
    words: [u32; WORDS],
}

impl Default for OpenLines {
    fn default() -> Self {
        Self::new()
    }
}

impl OpenLines {
    /// Every line closed, as `Aic::reset` leaves them.
    pub const fn new() -> Self {
        Self { words: [0; WORDS] }
    }

    /// Let `line` through. False, with nothing written, when no interrupt of
    /// the AIC is behind it.
    pub fn open<R: Regs>(&mut self, aic: &Aic<R>, line: u32) -> bool {
        if !aic.unmask(line) {
            return false;
        }
        self.words[(line / 32) as usize] |= 1 << (line % 32);
        true
    }

    /// Mask `line` and keep it so past its end of interrupt; see `open`.
    pub fn close<R: Regs>(&mut self, aic: &Aic<R>, line: u32) -> bool {
        if !aic.mask(line) {
            return false;
        }
        self.words[(line / 32) as usize] &= !(1 << (line % 32));
        true
    }

    /// End of interrupt: a line still open is unmasked, a closed one is left.
    pub fn finish<R: Regs>(&self, aic: &Aic<R>, line: u32) {
        if self.is_open(line) {
            aic.unmask(line);
        }
    }

    pub fn is_open(&self, line: u32) -> bool {
        self.words.get((line / 32) as usize).is_some_and(|w| w & (1 << (line % 32)) != 0)
    }
}
