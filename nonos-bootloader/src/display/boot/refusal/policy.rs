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

//! Refusals from the security policy, one per reason security/enforce gives.
//! Shown once that reason reaches the screen (letter of 2026-10-01).

use super::advice::Advice;

const fn a(title: &'static [u8], what: &'static [u8], remedy: &'static [u8]) -> Advice {
    Advice { title, what, remedy }
}

pub const FIRMWARE: &[u8] =
    b"Turn it on in the firmware settings, or choose an entry the menu shows as ready.";
/// The same, when the saved policy of kernel setup asks for Hardened.
pub const SAVED_POLICY: &[u8] =
    b"Turn it on in the firmware settings, or press K in the boot menu to change the saved policy.";

pub const NO_FLOOR: &[u8] =
    b"Start Standard once. A release that approves this machine then starts the floor.";
/// The same, when the saved policy holds Standard to Hardened.
pub const SAVED_NO_FLOOR: &[u8] =
    b"Press K in the boot menu and save Standard as the policy, which can start the floor.";

pub const NO_KEY: &[u8] = b"Start Standard, or use a release of N\xD8NOS whose loader has the key.";
/// The same, when the saved policy holds Standard to Hardened.
pub const SAVED_NO_KEY: &[u8] =
    b"Press K in the boot menu and save Standard as the policy, or use a release of N\xD8NOS whose loader has the key.";

pub const FLOOR: Advice = a(
    b"No rollback floor in the TPM",
    b"This entry needs the floor in the TPM that keeps older releases out, and the TPM has none.",
    NO_FLOOR,
);

pub const POLICY: [(&[u8], Advice); 9] = [
    (b"SecureBoot required", a(b"Secure Boot is off", b"Hardened boots only under UEFI Secure Boot.", FIRMWARE)),
    (b"PlatformKey required", a(b"No Secure Boot platform key", b"Hardened needs the platform key (PK) of the firmware enrolled.", FIRMWARE)),
    (b"SignatureDB required", a(b"No Secure Boot db", b"Hardened needs the signature database (db) of the firmware present.", FIRMWARE)),
    (b"TPM required", a(b"No TPM 2.0", b"Hardened measures the boot into a TPM 2.0 and found none.", FIRMWARE)),
    (b"HW RNG required", a(b"No hardware random number generator", b"Every boot needs a hardware random source for its keys; none answered.", b"Turn on RDRAND or the TPM in the firmware. A virtual machine needs virtio-rng.")),
    (b"BLAKE3 health check failed", a(b"BLAKE3 self-test failed", b"The BLAKE3 self-test of the loader gave a wrong answer on a known input.", b"This machine or the loader is damaged. Write the boot media again; if it repeats, report it.")),
    (b"Ed25519 health check failed", a(b"Ed25519 self-test failed", b"The Ed25519 self-test of the loader gave a wrong answer on a known input.", b"This machine or the loader is damaged. Write the boot media again; if it repeats, report it.")),
    (b"signing keys not loaded", a(b"No release keys in this loader", b"The loader carries no key to check the kernel signature with.", b"Use an official N\xD8NOS release, or rebuild the loader with its keys.")),
    (b"zero signing keys", a(b"No release keys in this loader", b"The loader carries no key to check the kernel signature with.", b"Use an official N\xD8NOS release, or rebuild the loader with its keys.")),
];
