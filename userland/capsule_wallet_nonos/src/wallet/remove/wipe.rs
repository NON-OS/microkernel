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

//! What is taken off this computer, in what order, over a store and a
//! keyring it is handed, so the screen proofs run it with ones that fail.

use alloc::vec::Vec;

/// The places a wallet is kept. Each true when it is gone from there.
pub trait Places {
    /// The sealed key a boot restores the wallet from.
    fn vault(&mut self) -> bool;
    fn words(&mut self) -> bool;
    fn history(&mut self) -> bool;
    /// A backup begun and never finished; the finished file stays.
    fn staging(&mut self) -> bool;
    fn accounts(&mut self) -> bool;
    /// One account's key in the keyring, with the words kept beside it.
    fn key(&mut self, id: u32) -> bool;
}

/// What was left behind, once the vault was gone.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Left {
    /// Sealed records on the disk that nothing opens by itself.
    pub disk: bool,
    /// Keys in the keyring's memory, gone when the computer is off.
    pub keys: bool,
}

/// Remove the wallet of the accounts `ids`, account 0 first, whose records
/// are on the disk or not. The vault goes first: without it no boot brings
/// the wallet back, whatever the power does then; None when it stayed, and
/// nothing else was touched. Account 0 goes last from the keyring, as the
/// others come from its words.
pub fn wipe(at: &mut impl Places, ids: &[u32], on_disk: bool) -> Option<Left> {
    if on_disk && !at.vault() {
        return None;
    }
    let mut left = Left::default();
    if on_disk {
        /* Every one is tried, whatever became of the one before. */
        let gone = [at.words(), at.history(), at.staging(), at.accounts()];
        left.disk = gone.contains(&false);
    }
    let gone: Vec<bool> = ids.iter().rev().map(|id| at.key(*id)).collect();
    left.keys = gone.contains(&false);
    Some(left)
}
