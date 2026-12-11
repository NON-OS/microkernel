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

//! The login and lock screen capsule baked ELF, ID cert, signed manifest
//! and attestation trailer (`LOGIN_*`), empty without `nonos-capsule-login`;
//! an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-login")]
pub(crate) const LOGIN_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_login/target/", "/release/login", "login");

#[cfg(feature = "nonos-capsule-login")]
pub(crate) const LOGIN_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("login", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-login")]
pub(crate) const LOGIN_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("login", "manifest");

#[cfg(feature = "nonos-capsule-login")]
pub(crate) const LOGIN_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("login", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-login")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !LOGIN_ELF.is_empty()
        && !LOGIN_NONOS_ID_CERT_BYTES.is_empty()
        && !LOGIN_MANIFEST_BYTES.is_empty()
        && !LOGIN_ATTESTATION_BYTES.is_empty(),
    "capsule_login built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-login"))]
pub(crate) const LOGIN_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-login"))]
pub(crate) const LOGIN_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-login"))]
pub(crate) const LOGIN_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-login"))]
pub(crate) const LOGIN_ATTESTATION_BYTES: &[u8] = &[];
