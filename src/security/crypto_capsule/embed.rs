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

//! The crypto capsule built-in image pieces: ELF, identity certificate,
//! manifest and attestation trailer under `nonos-capsule-crypto`, with a
//! compile-time check that none is empty, and empty slices otherwise.

#[cfg(feature = "nonos-capsule-crypto")]
pub(super) const CRYPTO_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_crypto/target/", "/release/crypto", "crypto");

#[cfg(feature = "nonos-capsule-crypto")]
pub(super) const CRYPTO_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("crypto", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-crypto")]
pub(super) const CRYPTO_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("crypto", "manifest");

#[cfg(feature = "nonos-capsule-crypto")]
pub(super) const CRYPTO_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("crypto", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-crypto")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !CRYPTO_ELF.is_empty()
        && !CRYPTO_NONOS_ID_CERT_BYTES.is_empty()
        && !CRYPTO_MANIFEST_BYTES.is_empty()
        && !CRYPTO_ATTESTATION_BYTES.is_empty(),
    "crypto_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-crypto"))]
pub(super) const CRYPTO_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-crypto"))]
pub(super) const CRYPTO_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-crypto"))]
pub(super) const CRYPTO_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-crypto"))]
pub(super) const CRYPTO_ATTESTATION_BYTES: &[u8] = &[];
