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

//! `spawn_driver_bt_usb_capsule`: checks the USB Bluetooth driver capsule
//! against the baked trust anchor and starts it as `driver.bt_usb0` on port
//! 4342, asking for IPC, Memory, Crypto, DeviceEnum, InputSource and Keyring.

use super::embed::{
    DRIVER_BT_USB_ATTESTATION_BYTES, DRIVER_BT_USB_ELF, DRIVER_BT_USB_MANIFEST_BYTES,
    DRIVER_BT_USB_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "driver.bt_usb0";
const SERVICE_PORT: u32 = 4342;
const REPLY_INBOX: &str = "endpoint.4294967368";
const REPLY_PORT: u32 = 4343;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_driver_bt_usb_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVER_BT_USB_ELF,
        nonos_id_cert_bytes: DRIVER_BT_USB_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_BT_USB_MANIFEST_BYTES,
        attestation_trailer: DRIVER_BT_USB_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // A class driver above xHCI: no device, MMIO, IRQ or DMA of its own;
        // the RTL8821C patch goes as HCI commands through driver.xhci0.
        // Crypto: CryptoHash. Pairing keys and nonces come from
        // CryptoRandom, which needs no capability. InputSource: it posts keys and motion as
        // driver.usb_hid0 does. Keyring: its bonds and its own IRK.
        // DeviceEnum, enumerate-only, claims nothing: MkInstallSource
        // serves the firmware packages of the boot medium to its holders alone.
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::Crypto.bit()
            | Capability::DeviceEnum.bit()
            | Capability::InputSource.bit()
            | Capability::Keyring.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
