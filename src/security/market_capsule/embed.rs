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

//! Build-time embed of the marketplace capsule binary. The
//! Makefile target `nonos-mk-market` produces the ELF; the
//! kernel feature `nonos-capsule-market` selects whether the
//! bytes are pulled into the kernel image or replaced by an
//! empty slice (no marketplace capsule available).

#[cfg(feature = "nonos-capsule-market")]
pub(super) const MARKET_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_market/target/", "/release/market", "market");

#[cfg(feature = "nonos-capsule-market")]
pub(super) const MARKET_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("market", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-market")]
pub(super) const MARKET_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("market", "manifest");

#[cfg(feature = "nonos-capsule-market")]
pub(super) const MARKET_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("market", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-market")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !MARKET_ELF.is_empty()
        && !MARKET_NONOS_ID_CERT_BYTES.is_empty()
        && !MARKET_MANIFEST_BYTES.is_empty()
        && !MARKET_ATTESTATION_BYTES.is_empty(),
    "market_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-market"))]
pub(super) const MARKET_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-market"))]
pub(super) const MARKET_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-market"))]
pub(super) const MARKET_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-market"))]
pub(super) const MARKET_ATTESTATION_BYTES: &[u8] = &[];
