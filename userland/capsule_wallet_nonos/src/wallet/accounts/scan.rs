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
//! Which further accounts a phrase restored from words is looked for at:
//! indices 1 to 7 on both paths, m/44'/60'/0'/0/i and the account's own
//! branch m/44'/60'/i'/0/0, in index order. A path is left once GAP of its
//! addresses in a row were never used. Pure, so the wallet proofs run it.

use alloc::vec::Vec;

use super::file::MAX_INDEX;

/// Unused addresses in a row after which a path is left.
pub const GAP: usize = 2;

/// One address looked at, and whether the chain shows it was ever used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Probe {
    pub index: u8,
    pub branched: bool,
    pub used: bool,
}

/// The next address to look at, or None when the scan is done. `room` is
/// how many more accounts the list holds.
pub fn next(seen: &[Probe], room: usize) -> Option<(u8, bool)> {
    if seen.iter().filter(|p| p.used).count() >= room {
        return None;
    }
    for index in 1..=MAX_INDEX {
        for branched in [false, true] {
            if seen.iter().any(|p| p.index == index && p.branched == branched) {
                continue;
            }
            let path = seen.iter().rev().filter(|p| p.branched == branched);
            if path.take_while(|p| !p.used).count() >= GAP {
                continue;
            }
            return Some((index, branched));
        }
    }
    None
}

/// The next address to look at, with `held` the paths of the accounts in
/// the list and `room` how many more it holds now. An account already held is
/// taken as used, so none is ever listed twice.
pub fn plan(seen: &mut Vec<Probe>, held: &[(u8, bool)], room: usize) -> Option<(u8, bool)> {
    loop {
        let found = seen.iter().filter(|p| p.used).count();
        let (index, branched) = next(seen, room + found)?;
        if !held.contains(&(index, branched)) {
            return Some((index, branched));
        }
        seen.push(Probe { index, branched, used: true });
    }
}

/// Whether an address was ever used: it sent a transaction or holds any
/// balance asked. None when the count of sent transactions was not read.
pub fn used(sent: Option<u64>, balances: &[Option<[u8; 32]>]) -> Option<bool> {
    let held = balances.iter().flatten().any(|b| b.iter().any(|x| *x != 0));
    sent.map(|n| n > 0 || held)
}
