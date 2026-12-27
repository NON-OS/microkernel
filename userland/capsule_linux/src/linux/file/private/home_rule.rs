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
//! Making a home and taking it away, as a rule over any store. No crate
//! paths here, so host proofs mount this file as it is.
//!
//! A home is the folder its key names, with home and root in it, under the
//! folder of every home. Each is made if missing, and each must then be a
//! folder: one the store says is not there, or is a file, or cannot be
//! asked about, keeps the program from starting. A home taken away is gone
//! only when the store says it is not there.

use alloc::vec::Vec;

/// What the store says of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    Folder,
    File,
    Missing,
    /// The store did not answer, or refused.
    Unknown,
}

/// The store a home lives in.
pub trait Store {
    /// Make a folder, with its parents; whether the store said it did.
    fn mkdir(&mut self, dir: &[u8]) -> bool;
    fn there(&mut self, path: &[u8]) -> There;
    /// Remove a folder and all in it.
    fn remove(&mut self, dir: &[u8]);
}

/// The folders a home at `at` is made of, outermost first.
pub fn folders(homes: &[u8], at: &[u8]) -> [Vec<u8>; 4] {
    [homes.to_vec(), at.to_vec(), [at, b"/home"].concat(), [at, b"/root"].concat()]
}

/// Make the home at `at` under `homes`: true when every folder of it is
/// there afterwards, made now or by an earlier run.
pub fn make(store: &mut impl Store, homes: &[u8], at: &[u8]) -> bool {
    folders(homes, at).iter().all(|dir| {
        if store.there(dir) == There::Folder {
            return true;
        }
        let _ = store.mkdir(dir);
        store.there(dir) == There::Folder
    })
}

/// Take the home at `at` away: true only when the store then says it is
/// not there.
pub fn take_away(store: &mut impl Store, at: &[u8]) -> bool {
    store.remove(at);
    store.there(at) == There::Missing
}
