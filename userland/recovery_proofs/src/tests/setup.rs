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

//! What each kernel setup choice leaves off at the spawn gate, what the
//! kernel makes of the record, and that the kernel really asks: the lines
//! that read a choice are held here.

use super::profile_refuse;
use super::setup_refuse::refused;
use crate::boot::handoff::api::setup_rule::{taken, Found};
use crate::boot::handoff::types::setup::*;
use crate::boot::handoff::BootProfile;
use crate::services::registry::nics::{Link, NICS};

fn with(slot: usize, v: u8) -> Choices {
    let mut c = taken(Found::Nothing).0;
    assert!(c.set(slot, v));
    c
}

const NET: [&str; 6] =
    ["net.core", "net.l2", "net.dns", "net.anon", "net.sockets", "tool.model-fetch"];
const SOUND_NAMES: [&str; 6] = [
    "driver.hda0",
    "driver.ac97_0",
    "driver.usb_audio0",
    "driver.usb_mic0",
    "audio.server",
    "driver.usb_mic0.1",
];
const REST: [&str; 5] =
    ["terminal", "app.files", "driver.nvme0", "driver.xhci0", "driver.usb_hid0"];

#[test]
fn the_network_off_starts_nothing_that_reaches_one() {
    let c = with(NETWORK, NETWORK_OFF);
    for name in NICS.iter().map(|(n, _)| *n).chain(NET) {
        assert_eq!(refused(&c, name), Some("the network is off"), "{name}");
    }
    assert!(REST.iter().all(|n| refused(&c, n).is_none()));
}

#[test]
fn wired_only_leaves_off_the_wifi_cards_alone() {
    let c = with(NETWORK, NETWORK_WIRED);
    for (name, link) in NICS {
        assert_eq!(refused(&c, name).is_some(), *link == Link::Wifi, "{name}");
    }
    assert!(NET.iter().all(|n| refused(&c, n).is_none()));
}

#[test]
fn each_part_turned_off_is_refused_and_nothing_else_is() {
    let camera: [&str; 2] = ["driver.uvc0", "driver.uvc0.1"];
    let cases: [(usize, &[&str]); 4] = [
        (SOUND, &SOUND_NAMES),
        (CAMERA, &camera),
        (BLUETOOTH, &["driver.bt_usb0"]),
        (USB_DISKS, &["driver.usb_msc0"]),
    ];
    for (slot, off) in cases {
        let c = with(slot, 1);
        for (other, names) in cases {
            for n in names {
                assert_eq!(refused(&c, n).is_some(), other == slot, "{n}");
            }
        }
        assert!(off.iter().all(|n| refused(&c, n).is_some()));
        assert!(REST.iter().chain(&NET).all(|n| refused(&c, n).is_none()));
    }
}

/// Sound here is what Safe Mode leaves off, less the demo.
#[test]
fn sound_off_covers_every_sound_capsule_safe_mode_knows() {
    let c = with(SOUND, 1);
    for name in SOUND_NAMES {
        assert!(profile_refuse::refused(BootProfile::Safe, name) && refused(&c, name).is_some());
    }
}

#[test]
fn a_loader_without_setup_changes_nothing() {
    let (c, why) = taken(Found::Nothing);
    assert_eq!(why, None);
    assert!(NICS.iter().map(|(n, _)| *n).chain(NET).all(|n| refused(&c, n).is_none()));
    assert!(!c.hardened() && !c.keeps_nothing() && c.serial() && c.cores(64) == 64);
}

#[test]
fn a_record_that_does_not_parse_gets_the_defaults_and_no_network() {
    let mut new = with(NETWORK, NETWORK_ON).encode();
    assert_eq!(taken(Found::Record(&new)), (with(NETWORK, NETWORK_ON), None));
    new[4] = 2;
    assert_eq!(taken(Found::Record(&new)), (DEFAULTS, Some(Refused::Version)));
    assert_eq!(taken(Found::Record(&[])), (DEFAULTS, Some(Refused::Length)));
    assert_eq!(taken(Found::Unreadable), (DEFAULTS, Some(Refused::Length)));
    assert!(!DEFAULTS.network());
}

/// The body of `f` in `src`.
fn body<'a>(src: &'a str, f: &str) -> &'a str {
    let at = src.find(f).unwrap_or_else(|| panic!("{f}"));
    &src[at..at + src[at..].find("\n}\n").expect("closed")]
}

#[test]
fn every_choice_is_read_where_it_acts() {
    let gate = include_str!(
        "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs"
    );
    assert!(body(gate, "fn check(").contains("super::setup_refuse::refused(&setup(), name)"));
    assert!(body(gate, "fn caps(").contains("if network_allowed() {"));
    let fetch = include_str!("../../../../src/userspace/tool_capsules/model_fetch/spawn.rs");
    assert!(fetch.contains("if !crate::boot::handoff::network_allowed() {"));
    let api = include_str!("../../../../src/boot/handoff/api/setup.rs");
    assert!(
        body(api, "fn network_allowed(").contains("boot_profile().network() && setup().network()")
    );
    assert!(body(api, "fn hardened_boot(")
        .contains("boot_profile() == BootProfile::Hardened || setup().hardened()"));
    let iommu = include_str!("../../../../src/memory/iommu/no_iommu.rs");
    assert!(iommu.contains("(hardened_boot(), profile == BootProfile::AirGapped)"));
    let share = include_str!("../../../../src/hardware/broker/confine/group_share.rs");
    assert!(share.contains("let hardened = hardened_boot() ||"));
    let keep = include_str!("../../../../src/security/zerostate/keep.rs");
    assert!(keep.contains("let chosen = !crate::boot::handoff::setup().keeps_nothing();"));
    assert!(keep.contains("let granted = chosen && may_arm("));
    let cores = include_str!("../../../../src/smp/init/ap_start.rs");
    assert!(cores.contains("let cores = crate::boot::handoff::setup().cores(usize::MAX);"));
    assert!(cores.contains("if cpu_id >= cores {"));
}

#[test]
fn the_record_is_read_before_the_first_choice_acts() {
    let init = include_str!("../../../../src/kernel_core/init/entry/microkernel_init.rs");
    let at = |s: &str| init.find(s).unwrap_or_else(|| panic!("{s}"));
    let read = at("crate::boot::handoff::read_setup();");
    assert!(at("init_vm_and_protection();\n") < read, "through the directmap");
    assert!(read < at("init_dma_protection();\n") && read < at("start_secondary_cpus();"));
}

#[test]
fn the_serial_log_off_keeps_the_tail_and_what_a_stop_says() {
    let core = include_str!("../../../../src/sys/serial/core.rs");
    let write = body(core, "pub fn write_byte(");
    let kept = write.find("super::tail::keep(ch);").expect("kept");
    assert!(kept < write.find("if !QUIET.load").expect("gated"));
    let fatal = body(core, "pub fn write_fatal_line(");
    let speaks = fatal.find("speak();").expect("speaks");
    assert!(speaks < fatal.find("write_bounded(").expect("writes"));
    let end = body(include_str!("../../../../src/boot/panic/end.rs"), "fn end(");
    assert!(end.contains("crate::sys::serial::speak();"));
}

/// Nothing kept is nothing written: the installers go past the store, by the
/// driver of the disk, so they do not start; an erase is a write too.
#[test]
fn nothing_kept_starts_no_installer_and_writes_no_sector() {
    let c = with(STORAGE, 1);
    for name in ["app.install", "app.install.1", "tool.install"] {
        assert_eq!(refused(&c, name), Some("nothing is kept on a disk"));
        assert_eq!(refused(&with(STORAGE, 0), name), None);
    }
    assert!(REST.iter().chain(&SOUND_NAMES).all(|n| refused(&c, n).is_none()));

    let keep = include_str!("../../../../src/security/zerostate/keep.rs");
    let write = body(keep, "fn store_write_allowed(");
    let nothing = write.find("if crate::boot::handoff::setup().keeps_nothing() {").expect("asks");
    assert!(nothing < write.find("may_write(").expect("before the erase rule"));
    let refuses = write[nothing..].find("return false;").expect("refuses");
    assert!(refuses < write[nothing..].find("may_write(").expect("then the rule"));
}

/// A person who opens the installer anyway is told why, in the dock by an
/// answer of its own and in first-boot setup by the boot flag.
#[test]
fn a_refused_installer_has_an_answer_of_its_own() {
    let queue = include_str!("../../../../src/syscall/microkernel/spawn_instance.rs");
    let asks = queue.find("app == PendingApp::Install && crate::boot::handoff::setup()");
    let said = &queue[asks.expect("asks")..];
    let answer = said.find("return ERRNO_ROFS;").expect("answers");
    assert!(answer < said.find("request_instance(").expect("then queues"));
    let errno = include_str!("../../../../src/syscall/microkernel/errnos.rs");
    assert!(errno.contains("pub const ERRNO_ROFS: i64 = -30;"));
    let shell = include_str!("../../../capsule_desktop_shell/src/state/says/launch.rs");
    assert!(shell.contains("-30 => KEEPS_NOTHING,"));
    let tool = include_str!("../../../../src/userspace/tool_capsules/run.rs");
    assert!(tool.contains("name == INSTALL_CLI_TOOL && crate::boot::handoff::setup()"));
    let flags = include_str!("../../../../src/syscall/microkernel/procstat_boot.rs");
    assert!(flags.contains("if setup().keeps_nothing() { BOOT_KEEPS_NOTHING } else { 0 }"));
}
