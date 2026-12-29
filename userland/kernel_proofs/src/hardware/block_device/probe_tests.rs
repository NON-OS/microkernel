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
//! The boot-matrix disk probe (probe.rs, nonos-matrix-usb-probe): one store
//! sector from the disk set beside the loader's copy, refused reads tried
//! again until a minute has passed, one line said; built by the matrix USB
//! cells alone, refused by the kernel in a release and by make image.

use super::probe_rule::{said, DIFFERS, GIVE_UP_MS, MATCHES, PROBE_LBA, REFUSED, SILENT};
use super::volume_rule::admits;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/{path}")).expect(path)
}

#[test]
fn a_read_says_whether_the_disk_holds_what_the_loader_read() {
    assert_eq!(said(true, true, false, 0), Some(MATCHES));
    assert_eq!(said(true, false, false, 0), Some(DIFFERS));
    assert_eq!(
        said(true, true, false, GIVE_UP_MS * 2),
        Some(MATCHES),
        "a late answer still counts"
    );
    assert_eq!(PROBE_LBA, 256, "the first store sector");
}

#[test]
fn a_refused_read_is_tried_again_for_a_minute() {
    assert_eq!(said(false, false, false, 0), None);
    assert_eq!(said(false, true, false, GIVE_UP_MS - 1), None);
    assert_eq!(said(false, false, false, GIVE_UP_MS), Some(SILENT));
    assert_eq!(GIVE_UP_MS, 60_000);
}

#[test]
fn a_caller_refusal_is_said_at_once_and_not_waited_out() {
    assert_eq!(said(false, false, true, 0), Some(REFUSED));
    assert!(REFUSED.contains("refused the probe as a caller"));
}

/// The probe is asked from the init loop, and init holds the ambient
/// capabilities alone: outside the scope of the own I/O of the kernel every disk
/// refuses it as a refusal of the caller, the walk keeps no disk and says nothing, and
/// the probe waits out its minute. So it reads inside that scope.
#[test]
fn the_probe_reads_inside_the_kernel_scope_since_init_holds_no_disk_right() {
    let ambient = read("src/process/core/table/ambient.rs");
    let caps = "Capability::CoreExec.bit() | Capability::IPC.bit() | Capability::Memory.bit();";
    assert!(ambient.contains(caps), "the ambient set init holds");
    let (driver, storage) = (false, false);
    assert!(!admits(false, driver, storage), "init outside a scope");
    assert!(admits(true, driver, storage), "init inside the scope");
    let probe = read("src/hardware/block_device/probe.rs");
    let scope = probe.find("match super::volume_scope::probe_scope() {").expect("the scope");
    let store =
        probe.find("Some(_scope) => super::read_store(PROBE_LBA, &mut disk),").expect("read in it");
    assert!(scope < store);
    assert!(probe.contains("let caller = read.is_err_and(super::refusal::of_caller);"));
    let scopes = read("src/hardware/block_device/volume_scope.rs");
    let gated = "#[cfg(feature = \"nonos-matrix-usb-probe\")]\npub(super) fn probe_scope() -> Option<VolumeScope> {\n    enter()\n}";
    assert!(scopes.contains(gated), "the probe scope exists only in the probe build");
    assert!(scopes
        .contains("pub fn volume_scope(_: &VolumeIo) -> Option<VolumeScope> {\n    enter()\n}"));
}

#[test]
fn the_probe_is_asked_from_the_init_loop_only_in_its_build() {
    let lp = read("src/userspace/init/supervisor/loop_impl.rs");
    let at = lp.find("crate::hardware::block_device::probe::tick(").expect("asked");
    assert!(lp[..at].trim_end().ends_with("#[cfg(feature = \"nonos-matrix-usb-probe\")]"));
    let probe = read("src/hardware/block_device/probe.rs");
    assert!(probe.contains("#[cfg(feature = \"nonos-release\")]\ncompile_error!("));
    assert!(probe.contains("if !super::store_copy::read(PROBE_LBA, &mut copy) {"));
    let module = read("src/hardware/block_device/mod.rs");
    assert!(module.contains("#[cfg(feature = \"nonos-matrix-usb-probe\")]\npub mod probe;"));
}
