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

//! A review the person wrote here, signed with the review key of this
//! machine. Its receipt is the install record of this machine for the app:
//! BLAKE3 in derive-key mode over the review key, the listing id and the
//! package installed, so it names this machine, this app and that release,
//! and no other machine can make it without the key.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_ed25519::KeyPair;
use nonos_review::{sign, Refused, Review};

pub const RECEIPT_CONTEXT: &str = "NONOS install receipt v1";
/// The receipt is keyed by a secret drawn from the seed of the review key,
/// so only this machine can make it, and the seed itself is never hashed
/// beside public bytes.
pub const RECEIPT_KEY_CONTEXT: &str = "NONOS install receipt key v1";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotWritten {
    Refused(Refused),
    /// The wall clock is not set, so no time could be named.
    NoClock,
}

pub fn receipt(seed: &[u8; 32], listing: &[u8], package: &[u8; 32]) -> [u8; 32] {
    receipt_by(&receipt_key(seed), listing, package)
}

/// The secret the receipts of this machine are keyed by.
pub fn receipt_key(seed: &[u8; 32]) -> [u8; 32] {
    blake3::derive_key(RECEIPT_KEY_CONTEXT, seed)
}

/// The receipt for `listing` and `package` under a receipt key.
pub fn receipt_by(key: &[u8; 32], listing: &[u8], package: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_keyed(key);
    h.update(RECEIPT_CONTEXT.as_bytes());
    h.update(&(listing.len() as u64).to_le_bytes());
    h.update(listing);
    h.update(package);
    *h.finalize().as_bytes()
}

/// The time to write a review at: now, or just after the review of the
/// same app it replaces, which every other machine asks to be later.
pub fn time_after(now: u64, was: Option<u64>) -> u64 {
    was.map_or(now, |was| now.max(was.saturating_add(1)))
}

/// The signed record, written at `now` in unix seconds.
pub fn written(
    kp: &KeyPair,
    (listing, package): (&[u8], [u8; 32]),
    stars: u8,
    text: &[u8],
    now: u64,
) -> Result<Vec<u8>, NotWritten> {
    if now == 0 {
        return Err(NotWritten::NoClock);
    }
    let text = core::str::from_utf8(text).map_err(|_| NotWritten::Refused(Refused::Text))?;
    let review = Review {
        stars,
        release: package,
        receipt: receipt(&kp.private, listing, &package),
        written_at: now,
        key: kp.public,
        listing: Vec::from(listing),
        text: String::from(text),
    };
    sign(&review, kp).map_err(NotWritten::Refused)
}
