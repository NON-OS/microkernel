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

//! What the kernel drives, which no capsule reaches.

use super::common::{holding, owner, IPC};
use super::held::{callers_of, endpoint_admits, inbox_admits};

/// Keyboards, pointers, the random source, USB storage and the hub walker
/// answer the kernel alone.
#[test]
fn what_the_kernel_drives_no_capsule_reaches() {
    let everyone: &'static [&'static str] = &[
        "compositor",
        "input_router",
        "wm",
        "app.terminal",
        "app.browser",
        "audio.server",
        "net.core",
        "driver.xhci0",
        "driver.usb_hid0",
        "driver.i2c_hid0",
    ];
    for ep in [
        "driver.ps2_kbd0",
        "driver.usb_hid0",
        "driver.usb_msc0",
        "driver.usb_hub0",
        "driver.virtio_rng",
    ] {
        assert_eq!(callers_of(ep), Some(&[][..]), "{ep} names a caller");
        assert!(!endpoint_admits(ep, None, owner(everyone)), "{ep} took a capsule");
        assert!(
            !inbox_admits([(ep, IPC, None)], holding(u64::MAX), owner(everyone)),
            "{ep} by pid, every bit held"
        );
    }
}

/// The I2C keyboard drivers answer setup alone, which asks each whether a
/// keyboard is there: every other name the system knows is refused, by name
/// and by pid.
#[test]
fn the_i2c_keyboard_drivers_answer_setup_and_no_other_capsule() {
    let names = include_str!("../../../../src/services/registry/system_names.txt");
    let others: Vec<&'static str> = names
        .lines()
        .map(str::trim)
        .filter(|n| !n.is_empty() && !n.starts_with('#') && *n != "app.setup_wizard")
        .collect();
    assert!(others.len() > 100, "the names were not read");
    for ep in ["driver.i2c_hid0", "driver.i2c_hid1"] {
        assert_eq!(callers_of(ep), Some(&["app.setup_wizard"][..]), "{ep}");
        assert!(endpoint_admits(ep, None, owner(&["app.setup_wizard"])), "{ep} refused setup");
        for other in &others {
            let is_other = |n: &str| n == *other;
            assert!(!endpoint_admits(ep, None, is_other), "{ep} took {other}");
        }
        let setup = owner(&["app.setup_wizard"]);
        assert!(inbox_admits([(ep, IPC, None)], holding(IPC), setup), "{ep} by pid");
        let any_other = |n: &str| others.contains(&n);
        assert!(
            !inbox_admits([(ep, IPC, None)], holding(u64::MAX), any_other),
            "{ep} by pid took another, every bit held"
        );
    }
}
