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

//! The video player app capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`VIDEO_PLAYER_*`), empty without
//! `nonos-capsule-video-player`; an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-video-player")]
pub(crate) const VIDEO_PLAYER_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_video_player/target/",
    "/release/video_player",
    "video_player"
);

#[cfg(feature = "nonos-capsule-video-player")]
pub(crate) const VIDEO_PLAYER_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("video_player", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-video-player")]
pub(crate) const VIDEO_PLAYER_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("video_player", "manifest");

#[cfg(feature = "nonos-capsule-video-player")]
pub(crate) const VIDEO_PLAYER_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("video_player", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-video-player")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !VIDEO_PLAYER_ELF.is_empty()
        && !VIDEO_PLAYER_NONOS_ID_CERT_BYTES.is_empty()
        && !VIDEO_PLAYER_MANIFEST_BYTES.is_empty()
        && !VIDEO_PLAYER_ATTESTATION_BYTES.is_empty(),
    "capsule_video_player built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-video-player"))]
pub(crate) const VIDEO_PLAYER_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-video-player"))]
pub(crate) const VIDEO_PLAYER_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-video-player"))]
pub(crate) const VIDEO_PLAYER_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-video-player"))]
pub(crate) const VIDEO_PLAYER_ATTESTATION_BYTES: &[u8] = &[];
