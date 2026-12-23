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

//! The bounds of an expansion: directory entries read for one pattern and
//! names a line gains, each refusing the line past it with a line that
//! says why, so a pattern over a large tree never stalls the terminal.

use crate::parse::MAX_ARGS;

/// Names one line may gain from its patterns: no more than it may hold.
pub const MAX_NAMES: usize = MAX_ARGS;
/// Directory entries one pattern may read, each listing counted as one
/// entry at least, so empty directories bound the work as well.
pub const MAX_LISTED: usize = 4096;

/// Past `MAX_NAMES`.
pub const TOO_MANY_NAMES: &[u8] = b"patterns matched more than 64 names, so nothing ran";
/// Past `MAX_LISTED`.
pub const TOO_MANY_LISTED: &[u8] =
    b"a pattern read more than 4096 directory entries, so nothing ran";
/// A name a word cannot carry: the parser quotes a word with one kind of
/// quote mark and has no escape for the other.
pub const BOTH_QUOTES: &[u8] = b"a matched name holds both quote marks, so nothing ran";

/// What a line has spent so far.
#[derive(Debug, Default)]
pub struct Budget {
    listed: usize,
    names: usize,
}

impl Budget {
    /// A new pattern starts: its entries are counted from none.
    pub fn next_word(&mut self) {
        self.listed = 0;
    }

    /// One listing of `entries` read for the pattern.
    ///
    /// # Errors
    /// `TOO_MANY_LISTED` once the pattern has read more than `MAX_LISTED`.
    pub fn read(&mut self, entries: usize) -> Result<(), &'static [u8]> {
        self.listed = self.listed.saturating_add(entries.max(1));
        if self.listed > MAX_LISTED {
            return Err(TOO_MANY_LISTED);
        }
        Ok(())
    }

    /// `count` names put on the line.
    ///
    /// # Errors
    /// `TOO_MANY_NAMES` once the line has gained more than `MAX_NAMES`.
    pub fn put(&mut self, count: usize) -> Result<(), &'static [u8]> {
        self.names = self.names.saturating_add(count);
        if self.names > MAX_NAMES {
            return Err(TOO_MANY_NAMES);
        }
        Ok(())
    }
}
