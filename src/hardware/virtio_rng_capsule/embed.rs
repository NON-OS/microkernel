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

//! Build-time embed of the virtio-rng driver capsule binary. The
//! Makefile target `nonos-mk-virtio-rng` produces the ELF; the
//! kernel feature `nonos-capsule-driver-virtio-rng` selects whether
//! the bytes are pulled into the kernel image or replaced by an
//! empty slice (no driver capsule available).

#[cfg(feature = "nonos-capsule-driver-virtio-rng")]
pub(super) const DRIVER_VIRTIO_RNG_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_virtio_rng/target/",
    "/release/driver_virtio_rng",
    "driver_virtio_rng"
);

#[cfg(feature = "nonos-capsule-driver-virtio-rng")]
pub(super) const DRIVER_VIRTIO_RNG_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_virtio_rng", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-virtio-rng")]
pub(super) const DRIVER_VIRTIO_RNG_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_virtio_rng", "manifest");

#[cfg(feature = "nonos-capsule-driver-virtio-rng")]
pub(super) const DRIVER_VIRTIO_RNG_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_virtio_rng", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-virtio-rng")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_VIRTIO_RNG_ELF.is_empty()
        && !DRIVER_VIRTIO_RNG_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_VIRTIO_RNG_MANIFEST_BYTES.is_empty()
        && !DRIVER_VIRTIO_RNG_ATTESTATION_BYTES.is_empty(),
    "virtio_rng_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-virtio-rng"))]
pub(super) const DRIVER_VIRTIO_RNG_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-virtio-rng"))]
pub(super) const DRIVER_VIRTIO_RNG_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-virtio-rng"))]
pub(super) const DRIVER_VIRTIO_RNG_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-virtio-rng"))]
pub(super) const DRIVER_VIRTIO_RNG_ATTESTATION_BYTES: &[u8] = &[];
