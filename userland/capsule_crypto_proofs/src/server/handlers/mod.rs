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

//! The pool handlers that hold secrets, compiled from the files of the capsule.

#[path = "../../../../capsule_crypto/src/server/handlers/aead_frame/mod.rs"]
pub mod aead_frame;
#[path = "../../../../capsule_crypto/src/server/handlers/aes256_gcm_open.rs"]
pub mod aes256_gcm_open;
#[path = "../../../../capsule_crypto/src/server/handlers/aes256_gcm_seal.rs"]
pub mod aes256_gcm_seal;
#[path = "../../../../capsule_crypto/src/server/handlers/chacha20_poly1305_open.rs"]
pub mod chacha20_poly1305_open;
#[path = "../../../../capsule_crypto/src/server/handlers/chacha20_poly1305_seal.rs"]
pub mod chacha20_poly1305_seal;
#[path = "../../../../capsule_crypto/src/server/handlers/ed25519_verify.rs"]
pub mod ed25519_verify;
#[path = "../../../../capsule_crypto/src/server/handlers/hkdf_sha256.rs"]
pub mod hkdf_sha256;
#[path = "../../../../capsule_crypto/src/server/handlers/hmac_core.rs"]
pub mod hmac_core;
#[path = "../../../../capsule_crypto/src/server/handlers/hmac_sha256.rs"]
pub mod hmac_sha256;
#[path = "../../../../capsule_crypto/src/server/handlers/x25519_public.rs"]
pub mod x25519_public;
#[path = "../../../../capsule_crypto/src/server/handlers/x25519_shared.rs"]
pub mod x25519_shared;
