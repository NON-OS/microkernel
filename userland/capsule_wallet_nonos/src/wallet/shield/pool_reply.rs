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

//! The answer of the Shield to OP_POOL_ADDRESS: the shielded pool account at tree
//! depth 26 that the recovery words open, as its nonos1 text and the short
//! fingerprint to compare two copies by eye. Pure, so the wallet proofs run
//! it on the host.

use alloc::string::String;

use shield_wire::{field, STATUS_OK};

/// `nonos1`, then base32 of the 1,249 address bytes and the 4 checksum bytes.
const POOL_LEN: usize = 6 + (1_253usize * 8).div_ceil(5);
const FINGERPRINT_LEN: usize = 10;

pub const NO_POOL: &str = "The shield gave no pool address, so nothing was copied.";

#[derive(Debug, PartialEq, Eq)]
pub struct PoolAddress {
    pub text: String,
    pub fingerprint: String,
}

fn base32(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
}

/// A whole pool address: the prefix, the exact length, lower case base32.
pub fn pool_text_ok(text: &str) -> bool {
    text.len() == POOL_LEN && text.strip_prefix("nonos1").is_some_and(base32)
}

/// The address and fingerprint of a reply that succeeded; a missing, cut or
/// garbled address or fingerprint is refused.
pub fn pool_from(status: i32, body: &str) -> Result<PoolAddress, &'static str> {
    if status != STATUS_OK {
        return Err(NO_POOL);
    }
    let text = field(body, "address").filter(|t| pool_text_ok(t)).ok_or(NO_POOL)?;
    let fingerprint = field(body, "fingerprint")
        .filter(|f| f.len() == FINGERPRINT_LEN && base32(f))
        .ok_or(NO_POOL)?;
    Ok(PoolAddress { text: String::from(text), fingerprint: String::from(fingerprint) })
}
