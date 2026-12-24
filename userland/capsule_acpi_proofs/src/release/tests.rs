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

//! The power-only build, the one every image ships: the backlight runs and
//! every other part that acts is off and gated where it runs, hot plug and
//! runtime wake among them; every op that acts answers EPERM but
//! SET_BRIGHTNESS; asking for a part left off is said, never silent; and
//! every image builds it.

use super::index::index;
use super::protocol::*;
use super::rule::Part::{self, *};
use super::rule::{notify_off, op_off, op_runs, runs, Off, ACTING_OPS, SHIPPED};
use super::sites::{gate, NOTIFY, REPLY, SITES};

const MK: &str = include_str!("../../../capsule_acpi/Capsule.mk");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn every_part_is_gated_on_in_full_and_off_in_power_only() {
    let mut gated: Vec<usize> = SITES.iter().map(|s| index(s.0)).collect();
    gated.dedup();
    assert_eq!(gated, (0..17).collect::<Vec<_>>(), "every part has a gate, in order");
    for (p, ..) in SITES {
        assert!(runs(false, p), "{p:?}: a full build runs it");
        assert_eq!(runs(true, p), SHIPPED.contains(&p), "{p:?}: power-only runs it if shipped");
    }
}

#[test]
fn the_release_ships_the_backlight_and_neither_hot_plug_nor_runtime_wake() {
    assert_eq!(SHIPPED, [Backlight]);
    assert!(runs(true, Backlight), "the backlight ships on");
    assert!(!runs(true, Hotplug), "hot plug ships off");
    assert!(!runs(true, DevicePower), "runtime wake ships off");
    let off: [Part; 15] = [
        Pic,
        Osc,
        Sleep,
        Reserved,
        Hidden,
        Hotplug,
        Platform,
        BatteryTrip,
        PowerOff,
        FixedButton,
        Cooling,
        Cpu,
        HwErrors,
        Ports,
        TypeC,
    ];
    for p in off {
        assert!(!runs(true, p), "{p:?} stays off");
    }
}

#[test]
fn asking_for_hot_plug_or_runtime_wake_in_this_release_is_said() {
    for value in [0u8, 1, 3, 4] {
        assert_eq!(notify_off(true, value, true), Some(Off::Hotplug), "check {value}");
        assert_eq!(notify_off(false, value, true), None, "a full build serves it");
    }
    assert_eq!(notify_off(true, 2, false), Some(Off::Wake), "a device's wake");
    assert_eq!(notify_off(false, 2, false), None);
    for value in [0x80u8, 0x81, 0x86, 5] {
        assert_eq!(notify_off(true, value, false), None, "{value:#x} is no part left off");
    }
    assert_eq!(op_off(true, OP_DEVICE_POWER), Some(Off::Wake));
    assert_eq!(op_off(false, OP_DEVICE_POWER), None);
    for op in [OP_PREPARE_SLEEP, OP_GPIO_EVENT, OP_SET_POWER_CAP, OP_SET_BRIGHTNESS, OP_STATUS] {
        assert_eq!(op_off(true, op), None, "op {op}");
    }
    let say =
        "ifadmits(op,sender,owner,group_of)&&!crate::release::op_on(op){crate::release::op_off(";
    assert!(flat(REPLY).contains(say), "a refused op that is a part left off is said");
    assert!(flat(NOTIFY).contains("crate::release::notify_off("), "an unserved Notify is said");
}

#[test]
fn each_gate_guards_its_call() {
    for (p, file, g, call) in SITES {
        let (src, g) = (flat(file), gate(file, g));
        let at = src.find(&g).unwrap_or_else(|| panic!("{p:?}: no gate {g}"));
        let block = &src[at + g.len()..];
        let end = block.find('}').unwrap_or(block.len());
        assert!(block[..end].contains(call), "{p:?}: {call} not under its gate");
    }
}

#[test]
fn power_only_refuses_exactly_the_ops_that_act() {
    let acting = [OP_PREPARE_SLEEP, OP_DEVICE_POWER, OP_GPIO_EVENT, OP_SET_POWER_CAP];
    assert_eq!(ACTING_OPS, acting);
    for op in 0..=255u8 {
        assert!(op_runs(false, op), "op {op} in a full build");
        assert_eq!(op_runs(true, op), !ACTING_OPS.contains(&op), "op {op}");
    }
    let answers = [OP_STATUS, OP_POWER, OP_THERMAL, OP_SMBIOS, OP_BRIGHTNESS, OP_SET_BRIGHTNESS];
    for op in answers.into_iter().chain([OP_LEGACY]) {
        assert!(op_runs(true, op), "op {op} reads, and answers");
    }
    let gate = "if!admits(op,sender,owner,group_of)||!crate::release::op_on(op){returnEPERM";
    assert!(flat(REPLY).contains(gate), "the op gate answers EPERM before any op runs");
}

#[test]
fn every_image_builds_the_power_only_capsule() {
    let line = MK.lines().find(|l| l.starts_with("CAPSULE_CARGO_FEATURES"));
    let features = line.and_then(|l| l.split(":=").nth(1)).map(str::trim);
    assert_eq!(features, Some("release-power-only"));
}
