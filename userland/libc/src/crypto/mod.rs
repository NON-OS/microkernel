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

mod decrypt;
mod decrypt_aad;
mod encrypt;
mod encrypt_aad;
mod hash;
mod keccak256;
mod machine_key;
mod prf;
mod random;
mod slice;
mod slice_aead;
mod slice_into;
mod x25519;

pub use decrypt::crypto_decrypt;
pub use decrypt_aad::crypto_decrypt_aad;
pub use encrypt::crypto_encrypt;
pub use encrypt_aad::crypto_encrypt_aad;
pub use hash::crypto_hash;
pub use keccak256::crypto_keccak256;
pub use machine_key::{
    crypto_machine_key, machine_key, MACHINE_KEY_LABEL_MAX, MACHINE_KEY_NO_TPM,
    MACHINE_KEY_WRONG_STATE,
};
pub use prf::{crypto_hkdf_sha256, crypto_hmac_sha256};
pub use random::crypto_random;
pub use slice::{
    hash_into, hkdf_sha256_into, hmac_sha256, keccak256, random_fill, x25519_public, x25519_shared,
};
pub use slice_aead::{
    aad_frame_body, decrypt_aad_into, decrypt_into, encrypt_aad_into, encrypt_into, AEAD_MAX_AAD,
    AEAD_TAG,
};
pub use slice_into::{hmac_sha256_into, keccak256_into, x25519_public_into, x25519_shared_into};
pub use x25519::{crypto_x25519_public, crypto_x25519_shared};
