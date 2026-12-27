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

//! Why setup has no Wi-Fi driver to ask, from the boot flags the kernel sets
//! (src/syscall/microkernel/procstat_header.rs), and the line and next step
//! each cause gives on the Network screen: a choice of the boot is named as
//! one, and only where the boot chose nothing is the driver blamed.

use nonos_libc::procstat_header::{
    BOOT_DMA_UNCONFINED, BOOT_NETWORK_OFF, BOOT_PROFILE_AIR_GAPPED, BOOT_PROFILE_RECOVERY,
    BOOT_PROFILE_SAFE, BOOT_WIFI_OFF,
};
use setup_screen_proofs::render::screens::network_lines::no_driver;
use setup_screen_proofs::setup::machine::{no_wifi_of, NoWifi};

fn said(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn each_choice_of_the_boot_is_the_cause_and_the_driver_only_without_one() {
    assert_eq!(no_wifi_of(0), NoWifi::Driver);
    assert_eq!(no_wifi_of(BOOT_NETWORK_OFF), NoWifi::SetupOff);
    assert_eq!(no_wifi_of(BOOT_WIFI_OFF), NoWifi::WiredOnly);
    assert_eq!(no_wifi_of(BOOT_DMA_UNCONFINED), NoWifi::DmaOff);
    for p in [BOOT_PROFILE_AIR_GAPPED, BOOT_PROFILE_SAFE, BOOT_PROFILE_RECOVERY] {
        assert_eq!(no_wifi_of(p | BOOT_NETWORK_OFF | BOOT_DMA_UNCONFINED), NoWifi::Profile);
    }
    // What stops more is said first: Network off stops wired too, and DMA
    // protection off stops every card, wired or not.
    assert_eq!(no_wifi_of(BOOT_NETWORK_OFF | BOOT_DMA_UNCONFINED), NoWifi::SetupOff);
    assert_eq!(no_wifi_of(BOOT_WIFI_OFF | BOOT_DMA_UNCONFINED), NoWifi::DmaOff);
}

#[test]
fn the_network_screen_names_the_cause_and_the_way_on() {
    let (line, next) = no_driver(NoWifi::SetupOff);
    assert!(said(line).starts_with("Kernel setup has Network off"), "{}", said(line));
    assert!(!said(line).contains("chip"), "the driver is not blamed");
    assert!(
        said(next.unwrap()).contains("press K in the boot menu and set Network to Wired and Wi-Fi")
    );
    let (line, next) = no_driver(NoWifi::WiredOnly);
    assert!(said(line).contains("Wired only") && said(next.unwrap()).starts_with("Use Ethernet"));
    let (line, next) = no_driver(NoWifi::DmaOff);
    assert!(said(line).starts_with("DMA protection is off"));
    assert!(said(next.unwrap()).contains("VT-d or AMD-Vi"));
    assert!(!said(next.unwrap()).contains("Ethernet"), "no card may be claimed, wired or not");
    let (line, next) = no_driver(NoWifi::Profile);
    assert!(said(line).contains("the boot menu chose it") && next.is_none());
    let (line, next) = no_driver(NoWifi::Driver);
    assert!(said(line).starts_with("No Wi-Fi driver is running"));
    assert!(said(next.unwrap()).starts_with("Use Ethernet or USB tethering"));
}
