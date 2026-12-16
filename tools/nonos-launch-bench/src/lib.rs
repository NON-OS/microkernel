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

//! The kernel sources a phase times through a library rather than the
//! binary: the capability core and the kernel Ed25519, mounted public so
//! every item they declare is reachable from here and their re-exports
//! raise nothing.

extern crate alloc;

#[path = "../../../src/capabilities/core/mod.rs"]
pub mod cap_core;

/// The kernel `crate::crypto` as its Ed25519 reaches it: the scheme, SHA-512,
/// the constant-time helpers and the error type are the kernel files. Key
/// generation draws its seed from the host (`random_api`).
pub mod crypto {
    pub mod asymmetric {
        #[path = "../../../../../src/crypto/asymmetric/ed25519/mod.rs"]
        pub mod ed25519;
    }

    #[path = "../../../../src/crypto/util/constant_time/mod.rs"]
    pub mod constant_time;

    pub mod util {
        pub use super::constant_time;
    }

    #[path = "../../../../src/crypto/hash/sha512/mod.rs"]
    pub mod sha512;

    #[path = "../../../../src/crypto/error.rs"]
    pub mod error;

    pub mod random_api {
        use std::io::Read;

        use super::error::{CryptoError, CryptoResult};

        /// The seed of a host key pair, from the host entropy device.
        pub fn get_bytes_secure(buffer: &mut [u8]) -> CryptoResult<()> {
            let mut source = std::fs::File::open("/dev/urandom")
                .map_err(|_| CryptoError::InsufficientEntropy)?;
            source.read_exact(buffer).map_err(|_| CryptoError::InsufficientEntropy)
        }
    }
}

#[cfg(test)]
mod ed25519_codec_tests;
