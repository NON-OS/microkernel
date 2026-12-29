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

//! The keys of the kept homes, with no I/O. One master key, drawn at random
//! once, is sealed under a key made from the passphrase key and the machine
//! root: neither alone opens it. Each listing's home has its own key, drawn
//! at random when the home is made, sealed under the master for that
//! listing alone. A new passphrase seals the same master again, so every
//! home's key still opens and none is sealed again.

use nonos_vault::{open, seal, OVERHEAD};

pub const KEY_LEN: usize = 32;
/// The sealed master, as the lock blob carries it.
pub const MASTER_SEALED_LEN: usize = KEY_LEN + OVERHEAD;
/// A listing's key, sealed under the master.
pub const KEY_SEALED_LEN: usize = KEY_LEN + OVERHEAD;

const KEK_LABEL: &[u8] = b"home/kek/1:";
const MASTER_RECORD: &[u8] = b"home/master/1";
const LISTING_RECORD: &[u8] = b"home/listing/1/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeError {
    /// It does not open: another passphrase, machine or listing.
    Wrong,
    /// No entropy, or bytes of the wrong length.
    NotMade,
}

fn wipe(b: &mut [u8]) {
    nonos_lock::wipe::secure_zero(b);
}

/// The key the master is sealed under: the machine root and the passphrase
/// key together.
pub fn kek(root: &[u8; 32], pass_key: &[u8; 32]) -> Result<[u8; 32], HomeError> {
    let mut label = [0u8; KEK_LABEL.len() + 32];
    label[..KEK_LABEL.len()].copy_from_slice(KEK_LABEL);
    label[KEK_LABEL.len()..].copy_from_slice(pass_key);
    let out = nonos_vault::subkey(root, &label).map_err(|_| HomeError::NotMade);
    wipe(&mut label);
    out
}

/// `master` sealed under `kek`, with the fresh `nonce`.
pub fn seal_master(
    kek: &[u8; 32],
    master: &[u8; 32],
    nonce: &[u8; 12],
) -> Result<[u8; MASTER_SEALED_LEN], HomeError> {
    let mut out = [0u8; MASTER_SEALED_LEN];
    match seal(kek, MASTER_RECORD, master, nonce, &mut out) {
        Ok(MASTER_SEALED_LEN) => Ok(out),
        _ => Err(HomeError::NotMade),
    }
}

/// The master in `sealed`, or Wrong when `kek` does not open it.
pub fn open_master(kek: &[u8; 32], sealed: &[u8]) -> Result<[u8; 32], HomeError> {
    if sealed.len() != MASTER_SEALED_LEN {
        return Err(HomeError::Wrong);
    }
    let mut out = [0u8; 32];
    match open(kek, MASTER_RECORD, sealed, &mut out) {
        Ok(KEY_LEN) => Ok(out),
        _ => {
            wipe(&mut out);
            Err(HomeError::Wrong)
        }
    }
}

fn listing_record(listing: &[u8], out: &mut [u8; 64]) -> Result<usize, HomeError> {
    if !nonos_lock::home_wire::listing_ok(listing) {
        return Err(HomeError::Wrong);
    }
    let n = LISTING_RECORD.len() + listing.len();
    out[..LISTING_RECORD.len()].copy_from_slice(LISTING_RECORD);
    out[LISTING_RECORD.len()..n].copy_from_slice(listing);
    Ok(n)
}

/// `key`, the home key of `listing`, sealed under `master` for it alone.
pub fn seal_key(
    master: &[u8; 32],
    listing: &[u8],
    key: &[u8; 32],
    nonce: &[u8; 12],
) -> Result<[u8; KEY_SEALED_LEN], HomeError> {
    let mut record = [0u8; 64];
    let n = listing_record(listing, &mut record)?;
    let mut out = [0u8; KEY_SEALED_LEN];
    match seal(master, &record[..n], key, nonce, &mut out) {
        Ok(KEY_SEALED_LEN) => Ok(out),
        _ => Err(HomeError::NotMade),
    }
}

/// The home key of `listing` in `sealed`; Wrong when it was sealed for
/// another listing or under another master.
pub fn open_key(master: &[u8; 32], listing: &[u8], sealed: &[u8]) -> Result<[u8; 32], HomeError> {
    if sealed.len() != KEY_SEALED_LEN {
        return Err(HomeError::Wrong);
    }
    let mut record = [0u8; 64];
    let n = listing_record(listing, &mut record)?;
    let mut out = [0u8; 32];
    match open(master, &record[..n], sealed, &mut out) {
        Ok(KEY_LEN) => Ok(out),
        _ => {
            wipe(&mut out);
            Err(HomeError::Wrong)
        }
    }
}
