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

//! The unified hash surface: `Hash256`, SHA-256, HMAC and HKDF over
//! SHA-256 and SHA-384, BLAKE3, SHA3-256, RIPEMD-160 and the SHA-1 of the
//! TPM SHA-1 bank, which no caller outside the crate reaches.

mod blake3;
mod hkdf;
pub(crate) mod hkdf_sha384;
mod hmac;
pub(crate) mod hmac_sha384;
mod ripemd160;
mod sha1_tpm;
pub mod sha256;
mod sha3;

pub type Hash256 = [u8; 32];

pub use blake3::blake3_hash;
pub use hkdf::{hkdf_expand, hkdf_extract};
pub use hkdf_sha384::{hkdf_expand_sha384, hkdf_extract_sha384};
pub use hmac::{hmac_sha256, hmac_verify};
pub use hmac_sha384::{hmac_sha384, hmac_sha384_verify};
pub use ripemd160::ripemd160;
pub(crate) use sha1_tpm::tpm_bank_sha1;
pub use sha256::sha256;
pub use sha3::sha3_256_hash;
