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

//! The socket service capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`NET_SOCKETS_*`), empty without
//! `nonos-capsule-net-sockets`; an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-net-sockets")]
pub(super) const NET_SOCKETS_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_net_sockets/target/",
    "/release/net_sockets",
    "net_sockets"
);

#[cfg(feature = "nonos-capsule-net-sockets")]
pub(super) const NET_SOCKETS_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_sockets", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-net-sockets")]
pub(super) const NET_SOCKETS_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_sockets", "manifest");

#[cfg(feature = "nonos-capsule-net-sockets")]
pub(super) const NET_SOCKETS_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_sockets", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-net-sockets")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !NET_SOCKETS_ELF.is_empty()
        && !NET_SOCKETS_NONOS_ID_CERT_BYTES.is_empty()
        && !NET_SOCKETS_MANIFEST_BYTES.is_empty()
        && !NET_SOCKETS_ATTESTATION_BYTES.is_empty(),
    "capsule_net_sockets built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-net-sockets"))]
pub(super) const NET_SOCKETS_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-sockets"))]
pub(super) const NET_SOCKETS_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-sockets"))]
pub(super) const NET_SOCKETS_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-sockets"))]
pub(super) const NET_SOCKETS_ATTESTATION_BYTES: &[u8] = &[];
