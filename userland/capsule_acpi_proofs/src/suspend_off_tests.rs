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

//! S3 and suspend-to-idle as this release ships them: off, and safe off.
//! The one switch (`suspend/switch.rs`) is off and no device may wake the
//! machine; PREPARE_SLEEP reaches S3 or idle only behind that switch and
//! answers any state but soft-off EINVAL; the kernel's half refuses every
//! step, so even a switch turned on would undo S3, not enter it; and the
//! power-only build refuses PREPARE_SLEEP outright. Read from the capsule's
//! own source, so a change to any of it fails here first.

use crate::release::protocol::{OP_PREPARE_SLEEP, OP_STATUS};
use crate::release::rule::{op_runs, runs, Part};

const SWITCH: &str = include_str!("../../capsule_acpi/src/suspend/switch.rs");
const PREPARE: &str = include_str!("../../capsule_acpi/src/sleep/prepare.rs");
const HARDWARE: &str = include_str!("../../capsule_acpi/src/suspend/hardware.rs");

fn flat(s: &str) -> String {
    s.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .flat_map(|l| l.split_whitespace())
        .collect()
}

#[test]
fn the_switch_is_off_and_no_device_may_wake_the_machine() {
    let s = flat(SWITCH);
    assert!(s.contains("pubconstSUSPEND:bool=false;"), "S3 and idle ship off");
    assert!(s.contains("pubconstWAKE_DEVICES:&[&[u8]]=&[];"), "no device is armed to wake");
}

#[test]
fn prepare_sleep_reaches_s3_or_idle_only_behind_the_switch() {
    let p = flat(PREPARE);
    assert!(p.contains("Some(3)ifcrate::suspend::SUSPEND=>returncrate::suspend::s3(acpi),"));
    assert!(p.contains("Some(0)ifcrate::suspend::SUSPEND=>returncrate::suspend::idle(acpi),"));
    assert!(p.contains("ifstate!=Some(SOFT_OFF){returnEINVAL;}"), "any other state: EINVAL");
    assert_eq!(p.matches("crate::suspend::").count(), 4, "no other way into suspend/");
}

#[test]
fn the_kernels_half_refuses_every_step() {
    let h = flat(HARDWARE);
    for step in ["set_waking_vector", "clear_wake_status", "arm_gpe", "sleep"] {
        let at = h.find(&format!("fn{step}(")).unwrap_or_else(|| panic!("{step}"));
        let body = &h[at..];
        let end = body.find('}').unwrap();
        assert!(body[..end].contains("Err(HwError::NotWired)"), "{step} answers NotWired");
    }
}

#[test]
fn the_shipped_build_refuses_prepare_sleep_and_runs_no_sleep_part() {
    assert!(!op_runs(true, OP_PREPARE_SLEEP), "EPERM before any state is read");
    assert!(op_runs(true, OP_STATUS));
    assert!(!runs(true, Part::Sleep));
}
