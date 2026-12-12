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
//! Why a record was not sealed or opened.

use nonos_seal::SealError;
use nonos_vault::VaultError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    /// The caller handed in an all-zero key or nonce: what a dead entropy
    /// source returns, and a nonce repeated under one key gives the key away.
    NoEntropy,
    /// A record of that label and id already has a key.
    Duplicate,
    /// No key for the record: never given one, or forgotten.
    NoKey,
    /// The output buffer is too short, or the blob shorter than a header.
    BadLength,
    /// The blob does not start with this format and version.
    BadHeader,
    /// The tag did not verify: wrong key, or the blob was changed.
    AuthFailed,
    /// The opened key table is not in its format: a length, an all-zero
    /// key, or records out of order or repeated.
    BadTable,
    /// The sealed table is older than the TPM counter says the newest is: a
    /// copy kept from before a forget.
    Stale { generation: u64, floor: u64 },
    /// The key table is that of an amnesic session, which is never sealed.
    Amnesic,
    /// The store image is not in its format: a length, the order of its
    /// records, a record id past the next one, or a key with no record.
    BadImage,
    /// Every record id has been handed out.
    Exhausted,
    /// The vault refused to seal or open the key table.
    Vault(VaultError),
}

impl From<SealError> for MemoryError {
    fn from(e: SealError) -> Self {
        match e {
            SealError::ShortBuffer => MemoryError::BadLength,
            SealError::AuthFailed | SealError::NonceExhausted => MemoryError::AuthFailed,
        }
    }
}
