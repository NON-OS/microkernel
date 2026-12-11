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

//! The pure rule of admitted copies: a table, kept for one boot, from the
//! measurement the spawn gate verified for an admitted program to what that
//! admission granted, and the caps a copy started under a parent receives.
//! No kernel state here, so kernel_proofs holds it.
//!
//! A program is recorded only once its admission succeeded, and never
//! removed, so an entry outlives every process of its measurement. The table
//! holds at most CAPACITY programs; a full one records nothing more, and a
//! copy of a program it does not hold is refused as any unsigned program is.

use alloc::collections::BTreeMap;

/// The most admitted programs the table keeps.
pub const CAPACITY: usize = 256;

/// What record() did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    Kept,
    /// The measurement was there: the grant of the first admission stands.
    Already,
    /// The table is full: nothing was recorded.
    Full,
}

pub struct Table<T> {
    entries: BTreeMap<[u8; 32], T>,
}

impl<T> Table<T> {
    pub const fn new() -> Self {
        Table { entries: BTreeMap::new() }
    }

    /// `grant` under `measured`, the gate measurement of the whole
    /// ELF, unless the measurement is held or the table is full.
    pub fn record(&mut self, measured: [u8; 32], grant: T) -> Recorded {
        if self.entries.contains_key(&measured) {
            return Recorded::Already;
        }
        if self.entries.len() >= CAPACITY {
            return Recorded::Full;
        }
        self.entries.insert(measured, grant);
        Recorded::Kept
    }

    /// The grant of the admitted program whose whole ELF measures `measured`;
    /// any other length or byte measures otherwise and finds nothing.
    pub fn find(&self, measured: &[u8; 32]) -> Option<&T> {
        self.entries.get(measured)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// The caps a copy starts with: what the admitted program was installed
/// with, inside what its parent holds, never wider. None when the parent
/// lacks a cap the program requires, which refuses the copy.
pub fn copy_caps(installed: u64, required: u64, parent_holds: u64) -> Option<u64> {
    if required & !parent_holds != 0 {
        return None;
    }
    Some(installed & parent_holds)
}
