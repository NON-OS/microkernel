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
use nonos_libc::encrypt_into;

use crate::store::types::StoreError;

use super::constants::ALGO_CHACHA20_POLY1305;

pub(in crate::store) fn seal(
    key: &[u8],
    nonce: &[u8],
    plain: &[u8],
    cipher: &mut [u8],
) -> Result<usize, StoreError> {
    // The key and nonce must be that of exactly an AEAD: a short one would have
    // had the kernel read past it.
    let (Ok(key), Ok(nonce)) = (key.try_into(), nonce.try_into()) else {
        return Err(StoreError::CryptoFailure);
    };
    let n = encrypt_into(ALGO_CHACHA20_POLY1305, key, nonce, plain, cipher);
    if n < 0 {
        return Err(StoreError::CryptoFailure);
    }
    Ok(n as usize)
}
