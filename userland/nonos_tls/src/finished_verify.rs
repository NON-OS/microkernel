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

use super::digest::Hash;

/*
 * The comparison is the MAC's own constant-time one. It was a plain array
 * equality, which stops at the first byte that differs.
 */
/// Whether `verify_data` is the peer's Finished over the transcript hash `th`.
pub fn verify(hash: Hash, secret: &[u8], th: &[u8], verify_data: &[u8]) -> bool {
    if verify_data.len() != hash.out_len() {
        return false;
    }
    let Some(key) = super::finished_key::finished_key(hash, secret) else { return false };
    super::hmac::verify(hash, &key, &[th], verify_data)
}
