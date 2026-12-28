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

//! Device drivers start only for hardware the machine has.
//!
//! Every storage driver is in the image, because which disk a machine keeps
//! NONOS on is not known when the image is built, and the network driver is
//! in it for the machines that have its device. A driver without its device
//! is refused by name rather than started: the virtio drivers poll for their
//! device without end, and each spawn costs an attestation the boot waits
//! for.

// Each driver whose spawn asks it first; one missing breaks its lone profile.
#![cfg(any(
    feature = "nonos-capsule-driver-ahci",
    feature = "nonos-capsule-driver-hda",
    feature = "nonos-capsule-driver-nvme",
    feature = "nonos-capsule-driver-sdhci",
    feature = "nonos-capsule-driver-ufs",
    feature = "nonos-capsule-driver-virtio-blk",
    feature = "nonos-capsule-driver-virtio-net",
    feature = "nonos-capsule-driver-e1000",
    feature = "nonos-capsule-driver-e1000e",
    feature = "nonos-capsule-driver-igc",
    feature = "nonos-capsule-driver-rtl8139",
    feature = "nonos-capsule-driver-rtl8169",
    feature = "nonos-capsule-driver-igb",
    feature = "nonos-capsule-driver-ixgbe",
    feature = "nonos-capsule-driver-iwlwifi",
    feature = "nonos-capsule-driver-rtl8821ce",
    feature = "nonos-capsule-driver-rtl8822ce",
    feature = "nonos-capsule-driver-mt7921",
    feature = "nonos-capsule-driver-rtl8852be"
))]

use crate::hardware::inventory::{present as has, HardwareFamily};

pub(super) fn present(prefix: &'static str, family: HardwareFamily) -> bool {
    if has(family) {
        return true;
    }
    crate::sys::bringup::not_spawned(prefix, "no controller present");
    false
}
