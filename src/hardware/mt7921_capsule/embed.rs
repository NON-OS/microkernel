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

//! The MediaTek MT7921 Wi-Fi driver capsule built-in ELF, ID certificate,
//! manifest and attestation trailer under `nonos-capsule-driver-mt7921`;
//! empty without it, and an empty piece fails the build.

#[cfg(feature = "nonos-capsule-driver-mt7921")]
pub(super) const DRIVER_MT7921_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_mt7921/target/",
    "/release/driver_mt7921",
    "driver_mt7921"
);

#[cfg(feature = "nonos-capsule-driver-mt7921")]
pub(super) const DRIVER_MT7921_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_mt7921", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-mt7921")]
pub(super) const DRIVER_MT7921_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_mt7921", "manifest");

#[cfg(feature = "nonos-capsule-driver-mt7921")]
pub(super) const DRIVER_MT7921_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_mt7921", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-mt7921")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_MT7921_ELF.is_empty()
        && !DRIVER_MT7921_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_MT7921_MANIFEST_BYTES.is_empty()
        && !DRIVER_MT7921_ATTESTATION_BYTES.is_empty(),
    "mt7921_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-mt7921"))]
pub(super) const DRIVER_MT7921_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-mt7921"))]
pub(super) const DRIVER_MT7921_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-mt7921"))]
pub(super) const DRIVER_MT7921_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-mt7921"))]
pub(super) const DRIVER_MT7921_ATTESTATION_BYTES: &[u8] = &[];
