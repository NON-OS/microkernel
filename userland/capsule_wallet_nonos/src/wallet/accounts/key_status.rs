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

//! Whether an account's public key is known to others. Any signature shows
//! it, a transaction, a message or a permit alike: the wallet marks the
//! account when it asks the keyring to sign anything with it, and a chain
//! that counts a sent transaction shows it too. A message signed elsewhere
//! before a restore leaves no trace, so the words speak of this wallet alone. Pure, for the host proofs.

/// What an account's public key is, as the account details say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStatus {
    NotShown,
    Public,
    Unknown,
}

/// From the mark this wallet keeps and the count of transactions the chain
/// says the account sent, None when that could not be read.
pub fn status(signed_here: bool, sent: Option<u64>) -> KeyStatus {
    match (signed_here, sent) {
        (true, _) | (_, Some(1..)) => KeyStatus::Public,
        (false, Some(0)) => KeyStatus::NotShown,
        (false, None) => KeyStatus::Unknown,
    }
}

pub fn words(s: KeyStatus) -> &'static str {
    match s {
        KeyStatus::NotShown => "Public key not shown by this wallet",
        KeyStatus::Public => "Public key is now public",
        KeyStatus::Unknown => "Unknown: the history could not be read",
    }
}
