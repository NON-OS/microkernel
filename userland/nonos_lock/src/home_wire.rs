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

//! The keyring's two home operations, as the keyring and the Linux
//! personality frame them: the key of a kept home, never the master that
//! seals it. Each listing's home has a key of its own, drawn at random when
//! the home is made and kept beside it sealed under the master; the master
//! never leaves the keyring and is there only while the screen is
//! unlocked. The keyring answers the personality's run role alone, by the
//! sender the kernel names, whatever a body says.
//!
//! | op | body | answer |
//! |---|---|---|
//! | `OP_HOME_NEW` 80 | `len u8 | listing` | 0 + `key[32]` + sealed key |
//! | `OP_HOME_OPEN` 81 | `len u8 | listing | sealed key` | 0 + `key[32]`; `E_WRONG` it is not that listing's |
//!
//! Either answers `E_LOCKED` while the screen is locked, and `E_NOKEEP` on
//! a machine that keeps no homes (no TPM, or no passphrase set).

use crate::wire::Secret;

pub const OP_HOME_NEW: u16 = 80;
pub const OP_HOME_OPEN: u16 = 81;
pub const OPS: [u16; 2] = [OP_HOME_NEW, OP_HOME_OPEN];

/// The screen is locked: no home key is had until it is opened.
pub const E_LOCKED: i32 = -37;
/// This machine keeps no homes.
pub const E_NOKEEP: i32 = -95;

pub const KEY_LEN: usize = 32;
/// The longest listing a home is kept for: the vault's record names are at
/// most 64 bytes, and a home's carries a prefix of 15.
pub const LISTING_MAX: usize = 48;

/// Whether `listing` names a listing a home may be kept for, as its run is
/// named (`deb:` before a Debian package): lowercase letters, digits, `.`,
/// `-`, `_` and `:`, from 1 to LISTING_MAX bytes.
pub fn listing_ok(listing: &[u8]) -> bool {
    (1..=LISTING_MAX).contains(&listing.len())
        && listing
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-:".contains(b))
}

fn request(seq: u32, op: u16, listing: &[u8], sealed: &[u8]) -> Option<Secret> {
    if !listing_ok(listing) {
        return None;
    }
    let mut v = alloc::vec::Vec::with_capacity(8 + 1 + listing.len() + sealed.len());
    v.extend_from_slice(&seq.to_le_bytes());
    v.extend_from_slice(&op.to_le_bytes());
    v.extend_from_slice(&0u16.to_le_bytes());
    v.push(listing.len() as u8);
    v.extend_from_slice(listing);
    v.extend_from_slice(sealed);
    Some(Secret::from(v))
}

/// `OP_HOME_NEW` for `listing`.
pub fn new_request(seq: u32, listing: &[u8]) -> Option<Secret> {
    request(seq, OP_HOME_NEW, listing, &[])
}

/// `OP_HOME_OPEN` of `sealed`, the key kept beside `listing`'s home.
pub fn open_request(seq: u32, listing: &[u8], sealed: &[u8]) -> Option<Secret> {
    if sealed.is_empty() {
        return None;
    }
    request(seq, OP_HOME_OPEN, listing, sealed)
}

/// A home op's body: the listing, and the rest (the sealed key of an open).
pub fn parse(body: &[u8]) -> Option<(&[u8], &[u8])> {
    let (&n, rest) = body.split_first()?;
    let listing = rest.get(..usize::from(n))?;
    listing_ok(listing).then(|| (listing, &rest[usize::from(n)..]))
}
