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

use super::keeper::{Keep, Keeper};
use super::open::{standing, Disk};
use super::record::{hash, Files, FIRST, NONCE};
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
    /// A key is kept already: the home is opened at its start, never made
    /// again over itself.
    Kept,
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

/// What the keep role does for the run role besides keeping records.
pub trait Forget {
    /// The whole home taken away; true once the keep role says so.
    fn forget(&mut self) -> bool;
}

/// The key of home `home`, standing at `stand`, as `store` (the disk read,
/// and the keep role) holds it: the one kept beside it, or for a home with
/// no record yet a new one, kept beside it first.
pub fn home_key<S: Disk + Keep + ?Sized>(
    store: &mut S,
    ring: &mut dyn Ring,
    home: &[u8; 8],
    stand: Stand,
) -> Result<[u8; 32], Unkeyed> {
    match store.whole(&name(home, KEY, 0)).map_err(|_| Unkeyed::Disk)? {
        Some(sealed) => ring.open_key(&sealed),
        None if stand != Stand::default() => Err(Unkeyed::Gone),
        None => {
            let (mut key, sealed) = ring.new_key()?;
            // As with a record: a put whose answer was lost may be on the
            // disk all the same, and is taken only if it is this key.
            if store.put(KEY, 0, &sealed) || store.there(KEY, 0) == Some(hash(&sealed)) {
                Ok(key)
            } else {
                wipe(&mut key);
                Err(Unkeyed::Disk)
            }
        }
    }
}

/// The home `files`, kept from now on, as the person chose: what a home
/// left without its key holds is taken away first, then a new key is kept
/// beside the home and the whole of it is its first record. The keeper of
/// it, or why there is none; a home whose first record was not taken is
/// taken away again rather than left keyed and empty.
pub fn start_keeping<S: Disk + Keep + Forget>(
    store: &mut S,
    ring: &mut dyn Ring,
    home: &[u8; 8],
    files: &Files,
    nonce: &mut dyn FnMut() -> [u8; NONCE],
) -> Result<Keeper, Unkeyed> {
    if store.whole(&name(home, KEY, 0)).map_err(|_| Unkeyed::Disk)?.is_some() {
        return Err(Unkeyed::Kept);
    }
    let stand = standing(store, home).map_err(|_| Unkeyed::Disk)?;
    if stand != Stand::default() && !store.forget() {
        return Err(Unkeyed::Disk);
    }
    let mut key = home_key(store, ring, home, Stand::default())?;
    let mut k = Keeper::new(*home, key, Stand::default(), FIRST, 0);
    wipe(&mut key);
    if k.snapshot(files, nonce, store).is_err() {
        drop(k);
        store.forget();
        return Err(Unkeyed::Disk);
    }
    Ok(k)
}

/// A key let go of.
pub fn wipe(key: &mut [u8; 32]) {
    for b in key.iter_mut() {
        // SAFETY: a plain write through a live &mut u8, kept by volatile.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
}
