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

//! The installer bypasses the block layer: it asks the drivers over IPC,
//! so the boot disk rule never sees its reads. What keeps it off the disk
//! NONOS runs from is the in-use record, beside the boot media checks of
//! the survey and the write target, read out of the source here: the
//! kernel names the kept disk even once it is failed for the boot and
//! keeps none to answer, the survey withholds that disk before it reads a
//! sector, and a write asks again before the first byte.

use crate::proofs_8::transport_takeover::text::{between, code};

const RECORDS: &str =
    include_str!("../../../../../src/syscall/microkernel/install_source_records.rs");
const SCAN: &str = include_str!("../../../../nonos_blk_client/src/disks/scan.rs");
const TARGET: &str = include_str!("../../../../nonos_blk_client/src/disks/target.rs");

#[test]
fn the_kernel_names_the_kept_disk_failed_or_not() {
    let in_use = between(RECORDS, "fn in_use(", "let (code, instance) = match backend.kind() {");
    let want = "fn in_use(offset: u64, out_ptr: u64, out_len: u64) -> i64 { \
                let Some(backend) = in_use_disk() else { return ERRNO_NOENT; };";
    assert_eq!(in_use, code(want), "a disk failed for the boot offered to the installer");
}

#[test]
fn the_record_names_the_service_of_the_disk() {
    let rest = between(RECORDS, "let Some(backend) = in_use_disk()", "pub(super) fn serve(");
    for arm in [
        "Kind::VirtioBlk => (VIRTIO_BLK, virtio_instance(backend.row_key())),",
        "Kind::Ahci => (AHCI, Some(0)),",
        "Kind::Nvme => (NVME, Some(0)),",
        "Kind::UsbMsc => (USB_MSC, Some(0)),",
        "serve(&in_use_record(code, instance), offset, out_ptr, out_len)",
    ] {
        assert!(rest.contains(&code(arm)), "the record names another disk: {arm}");
    }
}

#[test]
fn the_survey_withholds_the_disk_in_use_before_reading_it() {
    let scan = code(SCAN);
    let at = |s: &str| scan.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let running = "None if running_from(chosen, driver, instance) => withheld(device, RUNNING),";
    assert!(at(running) < at("Contents::probe(&device)"), "the disk in use read as a target");
    assert!(at("let chosen = ask();") < at(running));
}

#[test]
fn a_write_asks_again_before_its_first_byte() {
    let check = between(TARGET, "fn check_disk(&mut self)", "fn print(&self)");
    let kept = "if Booted::ask().by(&d).is_some() || running_from(ask(), d.driver, d.instance) \
                { return Err(WriteError::TargetKept); }";
    let at = check.find(&code(kept)).expect("a write to the disk in use");
    assert!(at < check.find("same_part(").expect("the part asked"));
}
