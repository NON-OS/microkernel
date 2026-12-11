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

//! The USB HID input driver capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`DRIVER_USB_HID_*`), empty without
//! `nonos-capsule-driver-usb-hid`; an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-driver-usb-hid")]
pub(super) const DRIVER_USB_HID_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_usb_hid/target/",
    "/release/driver_usb_hid",
    "driver_usb_hid"
);

#[cfg(feature = "nonos-capsule-driver-usb-hid")]
pub(super) const DRIVER_USB_HID_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_usb_hid", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-usb-hid")]
pub(super) const DRIVER_USB_HID_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_usb_hid", "manifest");

#[cfg(feature = "nonos-capsule-driver-usb-hid")]
pub(super) const DRIVER_USB_HID_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_usb_hid", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-usb-hid")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_USB_HID_ELF.is_empty()
        && !DRIVER_USB_HID_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_USB_HID_MANIFEST_BYTES.is_empty()
        && !DRIVER_USB_HID_ATTESTATION_BYTES.is_empty(),
    "capsule_driver_usb_hid built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-usb-hid"))]
pub(super) const DRIVER_USB_HID_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-usb-hid"))]
pub(super) const DRIVER_USB_HID_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-usb-hid"))]
pub(super) const DRIVER_USB_HID_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-usb-hid"))]
pub(super) const DRIVER_USB_HID_ATTESTATION_BYTES: &[u8] = &[];
