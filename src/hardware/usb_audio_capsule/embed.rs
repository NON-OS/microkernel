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

//! Embedded `driver_usb_audio` capsule pieces: ELF, NONOS ID cert, manifest
//! and attestation trailer under `nonos-capsule-driver-usb-audio`, empty
//! slices otherwise; a const assert rejects an empty built-in image.

#[cfg(feature = "nonos-capsule-driver-usb-audio")]
pub(super) const DRIVER_USB_AUDIO_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_usb_audio/target/",
    "/release/driver_usb_audio",
    "driver_usb_audio"
);

#[cfg(feature = "nonos-capsule-driver-usb-audio")]
pub(super) const DRIVER_USB_AUDIO_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_usb_audio", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-usb-audio")]
pub(super) const DRIVER_USB_AUDIO_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_usb_audio", "manifest");

#[cfg(feature = "nonos-capsule-driver-usb-audio")]
pub(super) const DRIVER_USB_AUDIO_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_usb_audio", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-usb-audio")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_USB_AUDIO_ELF.is_empty()
        && !DRIVER_USB_AUDIO_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_USB_AUDIO_MANIFEST_BYTES.is_empty()
        && !DRIVER_USB_AUDIO_ATTESTATION_BYTES.is_empty(),
    "usb_audio_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-usb-audio"))]
pub(super) const DRIVER_USB_AUDIO_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-usb-audio"))]
pub(super) const DRIVER_USB_AUDIO_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-usb-audio"))]
pub(super) const DRIVER_USB_AUDIO_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-usb-audio"))]
pub(super) const DRIVER_USB_AUDIO_ATTESTATION_BYTES: &[u8] = &[];
