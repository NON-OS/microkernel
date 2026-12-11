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

use nonos_amdgpu::vram::{Clear, ClearFault, PAGE};

/// VRAM as one byte per page: zero, or the tag of whoever last wrote it.
/// Starts dirty, as a card does after firmware and a past boot.
#[derive(Clone)]
pub struct Card {
    pub base: u64,
    pub pages: Vec<u8>,
    /// The next clear reports a fault and changes nothing.
    pub fail: bool,
}

impl Card {
    pub fn dirty(base: u64, pages: usize) -> Card {
        Card { base, pages: vec![0xEE; pages], fail: false }
    }

    fn span(&self, offset: u64, size: u64) -> std::ops::Range<usize> {
        assert!(offset.is_multiple_of(PAGE) && size.is_multiple_of(PAGE), "clear off page grain");
        let first = ((offset - self.base) / PAGE) as usize;
        first..first + (size / PAGE) as usize
    }

    pub fn read(&self, offset: u64, size: u64) -> &[u8] {
        &self.pages[self.span(offset, size)]
    }

    pub fn write(&mut self, offset: u64, size: u64, tag: u8) {
        let span = self.span(offset, size);
        self.pages[span].fill(tag);
    }
}

impl Clear for Card {
    fn clear(&mut self, offset: u64, size: u64) -> Result<(), ClearFault> {
        if std::mem::take(&mut self.fail) {
            return Err(ClearFault);
        }
        self.write(offset, size, 0);
        Ok(())
    }
}
