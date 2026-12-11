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

use core::sync::atomic::Ordering;

use super::authority::{publish, withdraw, Cells};
use super::epoch::advance;
use super::mint::{mint, Binding};
pub(crate) use super::rule::{Change, Refusal};
use super::rule::{advances_epoch, fate, issue, new_set, settle, Fate};

/// One PCB of a thread group: its authority cells and what its token binds.
pub(crate) struct Member<'a> {
    pub cells: Cells<'a>,
    pub binding: Binding,
}

/*
 * Every member gets the same new set, derived from `from` (the bits of the
 * PCB the change was asked for): a thread is its process and carries the
 * process capabilities. A revoke advances the epoch of each member before it
 * publishes that member token, so the old token of the member is stale from
 * the advance on, even if minting then fails. A member whose epoch cannot
 * advance is given an empty token: a refused revoke never leaves more
 * authority than the revoke asked for. A revoke that cannot mint at all
 * clears the list of the member, so nothing is left decided on the old token.
 */
pub(crate) fn reissue(members: &[Member], from: u64, change: Change) -> Result<(), Refusal> {
    let bits = new_set(from, change);
    let mut outcome = Ok(());
    for m in members {
        let advanced = if advances_epoch(change) { advance(m.cells.epoch) } else { None };
        let given = issue(bits, change, m.cells.epoch.load(Ordering::Acquire), advanced);
        let minted = mint(given.held, Binding { epoch: given.epoch, ..m.binding });
        outcome = settle(outcome, given.exhausted, minted.is_some());
        match (fate(change, minted.is_some()), minted) {
            (Fate::Publish, Some(token)) => publish(&m.cells, token),
            (Fate::Withdraw, _) => withdraw(&m.cells),
            _ => {}
        }
    }
    outcome
}
