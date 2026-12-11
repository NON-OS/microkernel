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

//! What a session holds in one asset.

use shielded_pool_core::note::Asset;
use shielded_pool_core::scan::View;

/// The notes of one asset, in units of the pool (10^9 base units of an
/// 18-decimal asset to the unit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The asset: the zero address is ETH.
    pub asset: Asset,
    /// The notes in the tree, which a transfer can spend now.
    pub spendable: u128,
    /// The payments received and not yet in the tree: the next transfer
    /// of anyone that names them inserts them.
    pub pending: u128,
    /// How many notes make the two sums.
    pub notes: u32,
}

impl Held {
    fn add(&mut self, value: u64, pending: bool) {
        let sum = if pending { &mut self.pending } else { &mut self.spendable };
        *sum = sum.saturating_add(u128::from(value));
        self.notes = self.notes.saturating_add(1);
    }
}

fn slot(out: &mut Vec<Held>, asset: Asset) -> Option<&mut Held> {
    if !out.iter().any(|h| h.asset == asset) {
        out.push(Held { asset, spendable: 0, pending: 0, notes: 0 });
    }
    out.iter_mut().find(|h| h.asset == asset)
}

/// Every asset `view` holds a note of, ETH first then by address.
pub(crate) fn of(view: &View) -> Vec<Held> {
    let mut out = Vec::new();
    for o in view.unspent() {
        if let Some(h) = slot(&mut out, o.note.asset) {
            h.add(o.note.value, false);
        }
    }
    for (_, n) in view.queued() {
        if let Some(h) = slot(&mut out, n.asset) {
            h.add(n.value, true);
        }
    }
    out.sort_by_key(|h| h.asset);
    out
}
