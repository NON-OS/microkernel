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

//! The ACPI service is held to the capsules its policy names ops for: the
//! power service, the shell, the I2C, GPIO and SPI touchpad capsules, and
//! Settings in
//! each of its windows. Settings is admitted for the read of the radio
//! switch alone: the capsule answers it no other op, and the power-off
//! endpoint, which shares no inbox with the ACPI service, still refuses it.

use super::acpi_policy::{admits, allowed, Allowed};
use super::common::{holding, owner, IPC};
use super::held::{callers_of, endpoint_admits, inbox_admits};

const CLIENTS: [&str; 10] = [
    "power",
    "desktop_shell",
    "driver.i2c_pci0",
    "driver.i2c_hid0",
    "driver.i2c_hid1",
    "driver.gpio0",
    "driver.spi_hid0",
    "app.settings",
    "app.settings.1",
    "app.settings.2",
];
const POLICY: &str = include_str!("../../../capsule_acpi/src/server/policy.rs");

#[test]
fn the_acpi_service_is_held_to_its_clients() {
    assert_eq!(callers_of("acpi"), Some(&CLIENTS[..]));
    for c in CLIENTS {
        assert!(endpoint_admits("acpi", None, move |n: &str| n == c), "{c}");
    }
}

#[test]
fn settings_is_named_for_the_radio_switch_alone() {
    let named: Vec<&str> =
        POLICY.lines().filter(|l| l.contains("Allowed::Services(&SETTINGS)")).collect();
    assert_eq!(named, ["        25 => Allowed::Services(&SETTINGS),"], "op 25 and no other");
    assert!(POLICY.contains("Allowed::AnyAdmitted => sender != 0 && !SETTINGS.iter().any(runs),"));
    for window in ["app.settings", "app.settings.1", "app.settings.2"] {
        assert!(!endpoint_admits("power.off", None, move |n: &str| n == window), "{window}");
    }
}

#[test]
fn no_other_capsule_reaches_the_acpi_service() {
    let others = owner(&["app.terminal", "app.browser", "net.core", "compositor", "app.hello"]);
    assert!(!endpoint_admits("acpi", None, &others));
    let served = [("acpi", IPC, None)];
    assert!(!inbox_admits(served, holding(u64::MAX), &others), "by pid");
}

/// The kernel's list and the service's policy name the same services, each
/// way: a service the policy answers is let send by the kernel, and the
/// kernel lets send no service the policy answers nothing.
#[test]
fn the_kernel_admits_to_acpi_exactly_whom_its_policy_answers() {
    let mut named: Vec<&[u8]> = (0..=255u8)
        .filter_map(|op| match allowed(op) {
            Allowed::Services(names) => Some(names.to_vec()),
            Allowed::AnyAdmitted | Allowed::Nobody => None,
        })
        .flatten()
        .collect();
    named.sort();
    named.dedup();
    let mut held: Vec<&[u8]> =
        callers_of("acpi").expect("acpi is held").iter().map(|n| n.as_bytes()).collect();
    held.sort();
    assert_eq!(named, held, "the policy and the held list name different services");
    let pid_of = |n: &[u8]| held.iter().position(|h| *h == n).map(|i| 100 + i as u32);
    for (i, _) in held.iter().enumerate() {
        let answered = (0..=255u8).any(|op| admits(op, 100 + i as u32, pid_of, |_| None));
        assert!(answered, "a service the kernel admits is answered no op");
    }
}
