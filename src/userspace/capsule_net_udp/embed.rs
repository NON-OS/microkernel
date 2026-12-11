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

//! Build-time embed of the `net.udp` userland capsule. Same shape
//! as the `net.l2` and `net.ip` embeds.

#[cfg(feature = "nonos-capsule-net-udp")]
pub(super) const NET_UDP_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_net_udp/target/", "/release/net_udp", "net_udp");

#[cfg(feature = "nonos-capsule-net-udp")]
pub(super) const NET_UDP_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_udp", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-net-udp")]
pub(super) const NET_UDP_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_udp", "manifest");

#[cfg(feature = "nonos-capsule-net-udp")]
pub(super) const NET_UDP_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("net_udp", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-net-udp")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !NET_UDP_ELF.is_empty()
        && !NET_UDP_NONOS_ID_CERT_BYTES.is_empty()
        && !NET_UDP_MANIFEST_BYTES.is_empty()
        && !NET_UDP_ATTESTATION_BYTES.is_empty(),
    "capsule_net_udp built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-net-udp"))]
pub(super) const NET_UDP_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-udp"))]
pub(super) const NET_UDP_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-udp"))]
pub(super) const NET_UDP_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-net-udp"))]
pub(super) const NET_UDP_ATTESTATION_BYTES: &[u8] = &[];
