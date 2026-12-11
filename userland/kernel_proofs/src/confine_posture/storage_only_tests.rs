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

//! The no-IOMMU posture without the consent, narrowed to the allowlist
//! (unconfined_rule.rs, NKA-2026-030): with no unit in service, a network,
//! USB, Wi-Fi or audio controller is never handed all of memory; the first
//! mass-storage controller and the first display controller claimed are,
//! each only it, again after its driver restarts. The consent widens it.

use super::unconfined_rule::{admits, slot_of, DISPLAY, MASS_STORAGE};

const NVME: u64 = 7;
const AHCI: u64 = 9;
const NETWORK: u8 = 0x02;
const SERIAL_BUS: u8 = 0x0C;
const MULTIMEDIA: u8 = 0x04;
const GPU: u64 = 11;
const GPU2: u64 = 13;

#[test]
fn the_first_storage_controller_goes_unconfined_and_keeps_its_slot() {
    assert!(admits(true, Some(MASS_STORAGE), None, NVME), "the first one");
    assert!(admits(true, Some(MASS_STORAGE), Some(NVME), NVME), "its driver restarted");
    assert!(!admits(true, Some(MASS_STORAGE), Some(NVME), AHCI), "a second one");
}

#[test]
fn the_first_display_controller_goes_unconfined_in_its_own_slot() {
    assert_ne!(slot_of(Some(DISPLAY)), slot_of(Some(MASS_STORAGE)), "one slot each");
    assert!(admits(true, Some(DISPLAY), None, GPU), "the first one, a storage slot taken or not");
    assert!(admits(true, Some(DISPLAY), Some(GPU), GPU), "its driver restarted");
    assert!(!admits(true, Some(DISPLAY), Some(GPU), GPU2), "a second one");
}

#[test]
fn no_other_bus_master_goes_unconfined() {
    for class in [NETWORK, SERIAL_BUS, MULTIMEDIA, 0x00, 0x06, 0x0D, 0xFF] {
        assert_eq!(slot_of(Some(class)), None, "class {class:#04x} has no slot");
        assert!(!admits(true, Some(class), None, NVME), "class {class:#04x}, slot free");
        assert!(!admits(true, Some(class), Some(NVME), NVME), "class {class:#04x}, its own id");
    }
    assert!(!admits(true, None, None, NVME), "a device the table does not hold");
}

#[test]
fn the_no_dma_protection_consent_keeps_the_posture_whole() {
    for class in [Some(MASS_STORAGE), Some(NETWORK), None] {
        assert!(admits(false, class, None, NVME));
        assert!(admits(false, class, Some(AHCI), NVME));
    }
}
