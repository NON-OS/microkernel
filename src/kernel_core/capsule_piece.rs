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

//! A capsule piece as the kernel holds it: the ELF, the ID certificate, the
//! signed manifest and the STARK trailer. By default each is compiled in with
//! `include_bytes!`. With the nonos-capsule-blobs feature each is linked in
//! instead (capsule_blobs), so a capsule change relinks the kernel rather
//! than recompiling it. Both forms read as `&[u8]` wherever the bytes are
//! used; only the embed tables name `Piece`.

/// A piece compiled in.
#[cfg(not(feature = "nonos-capsule-blobs"))]
pub type Piece = &'static [u8];
/// A piece linked in, read as `&[u8]` through its bounds check.
#[cfg(feature = "nonos-capsule-blobs")]
pub type Piece = &'static super::capsule_blobs::Blob;

/// The ELF of a capsule: built at `$dir` for the user target, as `$bin`; `$stem`
/// names it in the trust set and, linked, in the link.
#[cfg(not(feature = "nonos-capsule-blobs"))]
#[macro_export]
macro_rules! capsule_elf {
    ($dir:literal, $bin:literal, $stem:literal) => {
        include_bytes!(concat!($dir, env!("NONOS_USER_TARGET"), $bin))
    };
}

#[cfg(feature = "nonos-capsule-blobs")]
#[macro_export]
macro_rules! capsule_elf {
    ($dir:literal, $bin:literal, $stem:literal) => {
        $crate::capsule_link!($stem, "elf")
    };
}

/// The trust piece of a capsule: `nonos_id_cert`, `manifest` or `zk_trailer`, as
/// the seal wrote it under nonos-data/trust/capsules.
#[cfg(not(feature = "nonos-capsule-blobs"))]
#[macro_export]
macro_rules! capsule_trust {
    ($stem:literal, $piece:literal) => {
        $crate::baked_trust!(concat!("capsules/", $stem, ".", $piece, ".bin"))
    };
}

#[cfg(feature = "nonos-capsule-blobs")]
#[macro_export]
macro_rules! capsule_trust {
    ($stem:literal, $piece:literal) => {
        $crate::capsule_link!($stem, $piece)
    };
}
