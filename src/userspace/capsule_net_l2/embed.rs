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

//! Build-time embed of the `net.l2` userland capsule. The Makefile
//! recipe `nonos-mk-net-l2` builds the ELF; `nonos-mk-net-l2-sign`
//! emits the cert + manifest under the baked trust anchor. The
//! feature flag `nonos-capsule-net-l2` decides whether the bytes
//! are pulled into the kernel image or replaced by an empty slice.

#[cfg(feature = "nonos-capsule-net-l2")]
pub(super) const NET_L2_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_net_l2/target/", "/release/net_l2", "net_l2");

#[cfg(feature = "nonos-capsule-net-l2")]
pub(super) const NET_L2_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_l2", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-net-l2")]
pub(super) const NET_L2_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_l2", "manifest");

#[cfg(feature = "nonos-capsule-net-l2")]
pub(super) const NET_L2_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_l2", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-net-l2")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !NET_L2_ELF.is_empty()
        && !NET_L2_NONOS_ID_CERT_BYTES.is_empty()
        && !NET_L2_MANIFEST_BYTES.is_empty()
        && !NET_L2_ATTESTATION_BYTES.is_empty(),
    "capsule_net_l2 built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-net-l2"))]
pub(super) const NET_L2_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-l2"))]
pub(super) const NET_L2_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-l2"))]
pub(super) const NET_L2_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-l2"))]
pub(super) const NET_L2_ATTESTATION_BYTES: &[u8] = &[];
