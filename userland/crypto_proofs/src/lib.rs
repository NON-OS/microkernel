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

//! Known-answer proofs for the kernel crypto primitives. Each `#[path]` include
//! pulls the real `src/crypto` source, so the tests check production code
//! against the official standard vectors (RFC / NIST), not a copy of it. Run
//! with `cargo test` from this directory.

extern crate alloc;

// The real crypto source under test, with the minimal supporting types the
// primitives expect from their parent module.
pub mod crypto;
pub mod hash;
/* The attestation layouts of the kernel, which only the tests read. */
#[cfg(test)]
pub mod security;

#[cfg(test)]
mod aesgcm_tests;
#[cfg(test)]
mod blake3_tests;
// The kernel the seed mix of RNG (src/crypto/util/rng/global/mix.rs).
#[cfg(test)]
mod blake3_ref_tests;
#[cfg(test)]
mod boot_root_tests;
#[cfg(test)]
mod chacha_tests;
#[cfg(test)]
mod constant_time_tests;
#[cfg(test)]
mod ed25519_canonical_tests;
#[cfg(test)]
mod ed25519_field_tests;
#[cfg(test)]
mod ed25519_migration_tests;
#[cfg(test)]
mod ed25519_tests;
#[cfg(test)]
mod hex;
#[cfg(test)]
mod hkdf_tests;
#[cfg(test)]
mod hmac_tests;
#[cfg(test)]
mod keccak_kat_tests;
#[cfg(test)]
mod keygen_tests;
#[cfg(test)]
mod p256_low_s_tests;
#[cfg(test)]
mod p256_tests;
#[cfg(test)]
mod p384_tests;
#[cfg(test)]
#[path = "../../../src/crypto/util/rng/global/mix.rs"]
mod rng_seed_mix;
#[cfg(test)]
mod rng_seed_mix_tests;
#[cfg(test)]
mod rsa_fixture;
#[cfg(test)]
mod rsa_oaep_roundtrip_tests;
#[cfg(test)]
mod rsa_pkcs1_encoding_tests;
#[cfg(test)]
mod rsa_pss_roundtrip_tests;
#[cfg(test)]
mod rsa_rng_ok_tests;
#[cfg(test)]
mod rsa_rng_tests;
#[cfg(test)]
mod rsa_tests;
#[cfg(test)]
mod secure_zero_tests;
#[cfg(test)]
mod sha256_tests;
#[cfg(test)]
mod sha3_tests;
#[cfg(test)]
mod sha512_tests;

#[cfg(kani)]
mod ct_kani;
#[cfg(kani)]
mod secure_zero_kani;
