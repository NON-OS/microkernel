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

//! The copy of a four-level x86_64 page-table tree into fresh tables, pure
//! over a reader and a writer so a host test runs it. Every table of the
//! old tree gets a new frame, each once (a table named twice, as by a
//! recursive slot, is copied once and named twice); a 1 GiB leaf where
//! `split` says so becomes a table of 512 2 MiB leaves mapping the same
//! memory with the same flags. Every other entry is copied as it stands.

extern crate alloc;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

const ADDR: u64 = 0x000F_FFFF_FFFF_F000;
/// The address bits of a 1 GiB leaf; the rest are its flags, PAT at bit 12.
const ADDR_1G: u64 = 0x000F_FFFF_C000_0000;
const PRESENT: u64 = 1;
const HUGE: u64 = 1 << 7;
/// The bits of a 1 GiB leaf kept in the entry that names its new table.
const LINK: u64 = PRESENT | 1 << 1 | 1 << 2 | 1 << 63;

/// The tables being read and written, by physical address.
pub trait Tables {
    /// Entry `i` of `table`, or None when it cannot be read.
    fn entry(&self, table: u64, i: usize) -> Option<u64>;
    /// A zeroed table frame, or None.
    fn fresh(&mut self) -> Option<u64>;
    /// Set entry `i` of a fresh table.
    fn set(&mut self, table: u64, i: usize, value: u64);
}

/// The new tree: its root, the old tables, and every frame taken for it.
pub struct Copied {
    pub root: u64,
    pub old: Vec<u64>,
    pub fresh: Vec<u64>,
}

struct Walk<'a, T> {
    t: &'a mut T,
    split: &'a dyn Fn(u64) -> bool,
    made: BTreeMap<u64, u64>,
    fresh: Vec<u64>,
}

/// Copy the tree under `root`; Err with the frames already taken when a
/// table cannot be read or no fresh frame is given.
pub fn copy<T: Tables>(
    root: u64,
    t: &mut T,
    split: &dyn Fn(u64) -> bool,
) -> Result<Copied, Vec<u64>> {
    let mut w = Walk { t, split, made: BTreeMap::new(), fresh: Vec::new() };
    match w.table(root & ADDR, 4, 0) {
        Some(root) => Ok(Copied { root, old: w.made.into_keys().collect(), fresh: w.fresh }),
        None => Err(w.fresh),
    }
}

impl<T: Tables> Walk<'_, T> {
    fn take(&mut self) -> Option<u64> {
        let f = self.t.fresh()?;
        self.fresh.push(f);
        Some(f)
    }

    fn table(&mut self, old: u64, level: u8, base: u64) -> Option<u64> {
        if let Some(&new) = self.made.get(&old) {
            return Some(new);
        }
        let new = self.take()?;
        self.made.insert(old, new);
        for i in 0..512 {
            let e = self.t.entry(old, i)?;
            let va = virt(base, level, i);
            let names_table = level == 4 || level > 1 && e & HUGE == 0;
            let v = if e & PRESENT == 0 || level == 1 {
                e
            } else if level == 3 && e & HUGE != 0 && (self.split)(va) {
                self.split_gib(e)? | (e & LINK)
            } else if names_table {
                (e & !ADDR) | self.table(e & ADDR, level - 1, va)?
            } else {
                e
            };
            self.t.set(new, i, v);
        }
        Some(new)
    }

    /// A table of 2 MiB leaves for the 1 GiB leaf `e`.
    fn split_gib(&mut self, e: u64) -> Option<u64> {
        let pd = self.take()?;
        for j in 0..512u64 {
            self.t.set(pd, j as usize, (e & !ADDR_1G) | ((e & ADDR_1G) + (j << 21)));
        }
        Some(pd)
    }
}

/// The first address entry `i` of a table at `level` maps, from `base`.
fn virt(base: u64, level: u8, i: usize) -> u64 {
    let va = base | (i as u64) << (12 + 9 * (level as u64 - 1));
    if level == 4 && i >= 256 {
        va | 0xFFFF_0000_0000_0000
    } else {
        va
    }
}
