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

//! The signed bytes of the ACPI capsule, built by `nonos-mk` (userland/capsule_acpi/
//! Capsule.mk) and sealed with the standard capsules. Only a build with
//! `nonos-capsule-acpi` declares this module.

pub(super) const ACPI_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_acpi/target/", "/release/acpi", "acpi");

pub(super) const ACPI_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("acpi", "nonos_id_cert");

pub(super) const ACPI_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("acpi", "manifest");

pub(super) const ACPI_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("acpi", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !ACPI_ELF.is_empty()
        && !ACPI_NONOS_ID_CERT_BYTES.is_empty()
        && !ACPI_MANIFEST_BYTES.is_empty()
        && !ACPI_ATTESTATION_BYTES.is_empty(),
    "capsule_acpi built in with an empty image"
);
