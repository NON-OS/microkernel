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

//! What Settings asks of libc that the host has none of: no TPM answers the
//! machine-key probe, so no key exists here, and the broker lists no device,
//! so the Wi-Fi page finds no adapter. The record keeps the fields Settings
//! reads.

/// The answers of libc's machine_key, as libc numbers them.
pub const MACHINE_KEY_WRONG_STATE: i64 = -13;
pub const MACHINE_KEY_NO_TPM: i64 = -19;

/// The machine key of libc: on the host there is no TPM to derive one.
pub fn machine_key(_label: &[u8]) -> Result<[u8; 32], i64> {
    Err(MACHINE_KEY_NO_TPM)
}

/// One row of the broker's device table, as Settings reads it.
#[derive(Clone, Copy)]
pub struct DeviceRecord {
    pub bus_kind: u8,
    pub pci_class: u8,
    pub pci_subclass: u8,
    pub vendor: u16,
    pub device: u16,
}

impl DeviceRecord {
    pub const fn empty() -> Self {
        Self { bus_kind: 0, pci_class: 0, pci_subclass: 0, vendor: 0, device: 0 }
    }
}
