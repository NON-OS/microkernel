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

//! The pages each address space holds from MkMmap, by ASID: charged before
//! a map, given back by MkMunmap and forgotten when the space is freed. A
//! charge that would take an address space past `limit` is refused, and
//! leaves every other count as it was. Pure, so kernel_proofs holds it by
//! path.

/// The pages each of up to `N` address spaces holds.
pub struct Book<const N: usize> {
    slots: [Option<(u32, u64)>; N],
}

impl<const N: usize> Book<N> {
    pub const fn new() -> Self {
        Self { slots: [None; N] }
    }

    fn at(&self, asid: u32) -> Option<usize> {
        self.slots.iter().position(|s| matches!(s, Some((a, _)) if *a == asid))
    }

    /// `pages` more for `asid`, when it then holds no more than `limit`;
    /// false, and nothing changed, otherwise.
    pub fn charge(&mut self, asid: u32, pages: u64, limit: u64) -> bool {
        if pages == 0 {
            return true;
        }
        if let Some(i) = self.at(asid) {
            let Some((_, held)) = &mut self.slots[i] else { return false };
            return match held.checked_add(pages) {
                Some(next) if next <= limit => {
                    *held = next;
                    true
                }
                _ => false,
            };
        }
        if pages > limit {
            return false;
        }
        match self.slots.iter().position(Option::is_none) {
            Some(free) => {
                self.slots[free] = Some((asid, pages));
                true
            }
            None => false,
        }
    }

    /// `pages` given back by `asid`; never below none. A space that holds
    /// none leaves the book.
    pub fn uncharge(&mut self, asid: u32, pages: u64) {
        let Some(i) = self.at(asid) else { return };
        if let Some((_, held)) = &mut self.slots[i] {
            *held = held.saturating_sub(pages);
            if *held == 0 {
                self.slots[i] = None;
            }
        }
    }

    /// The space is freed: whatever it held is back.
    pub fn forget(&mut self, asid: u32) {
        if let Some(i) = self.at(asid) {
            self.slots[i] = None;
        }
    }

    /// What `asid` holds.
    pub fn held(&self, asid: u32) -> u64 {
        self.at(asid).and_then(|i| self.slots[i]).map_or(0, |(_, p)| p)
    }
}
