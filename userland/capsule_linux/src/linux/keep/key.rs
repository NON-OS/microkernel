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

//! The key of a kept home at the start of its program. The keyring holds
//! the master and gives a home's key only to the run role while the screen
//! is unlocked; the home keeps its own key beside it as the keyring sealed
//! it. A home with records and no key beside it is not opened: a new key
//! would not open what was written.

use alloc::vec::Vec;

use super::keeper::Keep;
use super::open::Disk;
use super::record::hash;
use super::rule::Stand;
use super::wire::{name, KEY};

/// Why no key was had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unkeyed {
    /// The screen is locked.
    Locked,
    /// This machine keeps no homes.
    NoKeep,
    /// The kept key is not this listing's, or the master no longer opens it.
    Wrong,
    /// The keyring does not answer now.
    Busy,
    /// Records are kept and their key is not.
    Gone,
    /// The disk did not read or did not take the key.
    Disk,
}

/// The keyring, as a kept home asks it for its key.
pub trait Ring {
    /// A new key, and the key as the keyring sealed it to be kept.
    fn new_key(&mut self) -> Result<([u8; 32], Vec<u8>), Unkeyed>;
    /// The key that `sealed` holds.
    fn open_key(&mut self, sealed: &[u8]) -> Result<[u8; 32], Unkeyed>;
}

/// The key of home `home`, standing at `stand`: the one kept beside it, or
/// for a home with no record yet a new one, kept beside it first.
pub fn home_key<D: Disk + ?Sized>(
    disk: &mut D,
    keep: &mut dyn Keep,
    ring: &mut dyn Ring,
    home: &[u8; 8],
    stand: Stand,
) -> Result<[u8; 32], Unkeyed> {
    match disk.whole(&name(home, KEY, 0)).map_err(|_| Unkeyed::Disk)? {
        Some(sealed) => ring.open_key(&sealed),
        None if stand != Stand::default() => Err(Unkeyed::Gone),
        None => {
            let (mut key, sealed) = ring.new_key()?;
            // As with a record: a put whose answer was lost may be on the
            // disk all the same, and is taken only if it is this key.
            if keep.put(KEY, 0, &sealed) || keep.there(KEY, 0) == Some(hash(&sealed)) {
                Ok(key)
            } else {
                wipe(&mut key);
                Err(Unkeyed::Disk)
            }
        }
    }
}

/// A key let go of.
pub fn wipe(key: &mut [u8; 32]) {
    for b in key.iter_mut() {
        // SAFETY: a plain write through a live &mut u8, kept by volatile.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
}
