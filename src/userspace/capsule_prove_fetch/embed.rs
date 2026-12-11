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

//! nonos.prove.fetch ELF, identity certificate, signed manifest and
//! attestation trailer, baked at build time. Empty when the feature is off,
//! so the spawn refuses and nothing runs.

#[cfg(feature = "nonos-capsule-prove-fetch")]
pub(super) const ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_prove_fetch/target/",
    "/release/prove-fetch",
    "prove-fetch"
);

#[cfg(feature = "nonos-capsule-prove-fetch")]
pub(super) const CERT: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("prove-fetch", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-prove-fetch")]
pub(super) const MANIFEST: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("prove-fetch", "manifest");

#[cfg(feature = "nonos-capsule-prove-fetch")]
pub(super) const ATTESTATION: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("prove-fetch", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-prove-fetch")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !ELF.is_empty() && !CERT.is_empty() && !MANIFEST.is_empty() && !ATTESTATION.is_empty(),
    "capsule_prove_fetch built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-prove-fetch"))]
pub(super) const ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-prove-fetch"))]
pub(super) const CERT: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-prove-fetch"))]
pub(super) const MANIFEST: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-prove-fetch"))]
pub(super) const ATTESTATION: &[u8] = &[];
