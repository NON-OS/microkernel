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

//! Which further accounts of a phrase to look at next: the accounts' own
//! branches m/44'/60'/i'/0/0 first, then the old path m/44'/60'/0'/0/i, each
//! from index 1 until GAP addresses in a row were never used, or the last
//! index an account can have. A few addresses at a time, so that one read
//! asks for them all. Pure, so the wallet proofs run it.

use super::file::MAX_INDEX;

/// Unused addresses in a row after which a path is left.
pub const GAP: u8 = 20;
/// The most addresses one read asks about.
pub const BATCH: u8 = 10;

/// How far one path was looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Path {
    /// The next index to look at.
    next: u8,
    /// Unused addresses in a row before it.
    empty: u8,
}

/// The addresses of one read: `count` accounts from `from` on one path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub branched: bool,
    pub from: u8,
    pub count: u8,
}

impl Look {
    /// The accounts looked at, in the order they are asked about.
    pub fn paths(&self) -> impl Iterator<Item = (u8, bool)> {
        let branched = self.branched;
        (self.from..self.from.saturating_add(self.count)).map(move |i| (i, branched))
    }
}

/// How far both paths were looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walk {
    branch: Path,
    old: Path,
}

impl Default for Walk {
    fn default() -> Self {
        let start = Path { next: 1, empty: 0 };
        Self { branch: start, old: start }
    }
}

impl Walk {
    /// The next addresses to look at, or None when both paths are left.
    pub fn next(&self) -> Option<Look> {
        [(self.branch, true), (self.old, false)].into_iter().find_map(|(p, branched)| {
            let left = (MAX_INDEX + 1).saturating_sub(p.next);
            let count = GAP.saturating_sub(p.empty).min(BATCH).min(left);
            (count > 0).then_some(Look { branched, from: p.next, count })
        })
    }

    /// Whether each address of `look` was used, in its order.
    pub fn took(&mut self, look: &Look, used: impl Iterator<Item = bool>) {
        let path = if look.branched { &mut self.branch } else { &mut self.old };
        for used in used.take(look.count.into()) {
            path.next = path.next.saturating_add(1);
            path.empty = if used { 0 } else { path.empty.saturating_add(1) };
        }
    }

    /// GAP more unused addresses are looked past on each path.
    pub fn further(&mut self) {
        (self.branch.empty, self.old.empty) = (0, 0);
    }

    /// Whether no account further out can be opened by this wallet.
    pub fn at_the_end(&self) -> bool {
        self.branch.next > MAX_INDEX && self.old.next > MAX_INDEX
    }

    /// How many addresses were looked at.
    pub fn looked(&self) -> u16 {
        u16::from(self.branch.next) + u16::from(self.old.next) - 2
    }
}
