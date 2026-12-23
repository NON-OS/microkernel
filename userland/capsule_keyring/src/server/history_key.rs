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

//! The key that seals the history of a wallet on its disk. It comes one way
//! from the secret of the wallet's first account: whoever holds it can open
//! that history and nothing else, and the same wallet has the same key.

const LABEL: &[u8] = b"NONOS wallet history key v1";

/// The history key of the account secret `secret`.
pub fn derive(secret: &[u8; 32]) -> [u8; 32] {
    let mut wide = nonos_hd::hmac_sha512(secret, LABEL);
    let mut key = [0u8; 32];
    key.copy_from_slice(&wide[..32]);
    crate::wipe::wipe(&mut wide[..]);
    key
}
