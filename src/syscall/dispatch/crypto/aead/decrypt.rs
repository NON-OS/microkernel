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

//! `handle_crypto_decrypt`: the AEAD decrypt syscall; checks the `Crypto`
//! capability and algorithm, copies key, nonce and ciphertext in, opens it
//! in the crypto capsule and writes the plaintext out.

use super::{algorithm, constants::MAX_AEAD_PLAINTEXT, constants::TAG_LEN, copy};
use crate::capabilities::Capability;
use crate::syscall::dispatch::crypto::error::{map_capsule_error, CryptoErrorContext};
use crate::syscall::dispatch::{errno, require_capability};
use crate::syscall::SyscallResult;

pub fn handle_crypto_decrypt(
    algo: u64,
    key_ptr: u64,
    nonce_ptr: u64,
    ciphertext_ptr: u64,
    ciphertext_len: u64,
    plaintext_ptr: u64,
) -> SyscallResult {
    if let Err(e) = require_capability(Capability::Crypto) {
        return e;
    }
    if let Err(e) = algorithm::require_known(algo) {
        return e;
    }
    if ciphertext_len as usize <= TAG_LEN {
        return errno(22);
    }
    let mut key = match copy::read_array::<32>(key_ptr) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let done = open_with(algo, &key, nonce_ptr, ciphertext_ptr, ciphertext_len, plaintext_ptr);
    // The key is wiped in this frame on every way out of the open.
    crate::crypto::secure_zero(&mut key);
    done
}

fn open_with(
    algo: u64,
    key: &[u8; 32],
    nonce_ptr: u64,
    ciphertext_ptr: u64,
    ciphertext_len: u64,
    plaintext_ptr: u64,
) -> SyscallResult {
    let nonce = match copy::read_array::<12>(nonce_ptr) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let max_ciphertext = MAX_AEAD_PLAINTEXT + TAG_LEN;
    let ciphertext = match copy::read_vec(ciphertext_ptr, ciphertext_len, max_ciphertext) {
        Ok(v) => v,
        Err(e) => return e,
    };
    match algorithm::open(algo, key, &nonce, &[], &ciphertext) {
        Ok(mut pt) => {
            let done = copy::write_result(plaintext_ptr, &pt);
            // The plaintext is wiped in this frame once it is handed on, or refused.
            crate::crypto::secure_zero(&mut pt);
            done
        }
        Err(e) => map_capsule_error(e, CryptoErrorContext::Authenticated),
    }
}
