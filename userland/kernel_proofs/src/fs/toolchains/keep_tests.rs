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

//! Who keeps a disk for the toolchains (src/fs/toolchains/list.rs). A store
//! read the loader copy holds is answered without keeping one, so on a boot
//! that writes no store nothing kept the installed disk and the list said
//! NotYet for the whole boot: `/toolchains` empty, and no `[BLOCK]` line.

use crate::proofs_8::transport_takeover::text::{between, code};

const LIST: &str = include_str!("../../../../../src/fs/toolchains/list.rs");
const STORE_READ: &str = include_str!("../../../../../src/syscall/microkernel/store_read.rs");
const KEEP: &str = include_str!("../../../../../src/fs/toolchains/keep.rs");
const BOOT_PASS: &str = include_str!("../../../../../src/hardware/block_device/boot_pass.rs");

#[test]
fn a_store_read_the_copy_holds_keeps_no_disk() {
    let read =
        between(STORE_READ, "if crate::hardware::block_device::store_copy::read(", "len as i64\n}");
    assert!(!read.contains("selected"), "the copy path keeps a disk now; the list need not");
    let first = code(STORE_READ).find("store_copy::read(").expect("the copy is asked");
    assert!(first < code(STORE_READ).find("read_store(").expect("then the disk"));
}

#[test]
fn the_list_reads_the_partition_only_after_it_asks_for_a_disk() {
    let body = between(LIST, "pub(super) fn listed()", "fn refused(");
    let at = |s: &str| body.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let extent = "let extent = || tools().map(|e| (e.first, e.sectors));";
    let ask = "let found = match decide(records.len(), keep_disk, extent, read, parse)";
    assert!(at("if let Some(held) = LISTED.get() { return Ok(held); }") < at(extent));
    assert!(at(extent) < at(ask));
    let first_tools = at("tools()");
    assert_eq!(first_tools, at(extent) + code("let extent = || ").len(), "tools read early");
    assert_eq!(body.matches("keep_disk").count(), 1, "a pass the pin does not know");
    let listed = "say(&TOLD, &listed_line(tools().map_or(0, |e| e.first), found.len()));";
    assert!(at(ask) < at(listed));
    assert_eq!(body.matches("tools()").count(), 2);
    assert!(!code(LIST).contains("selected"), "the list starts a full selection pass");
}

#[test]
fn the_list_asks_spaced_bounded_and_only_for_an_admitted_caller() {
    let keep = code(KEEP);
    let at = |s: &str| keep.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let admitted = "if !crate::process::current_pid().is_some_and(disk_caller_admitted) \
                    { return false; }";
    let ask = "match ASKS.ask(uptime_ms(), || boot_disk().is_some()) {";
    assert!(at("if chosen().is_some() { return true; }") < at(admitted));
    assert!(at(admitted) < at(ask), "a pass for a caller every row refuses");
    assert_eq!(keep.matches("boot_disk()").count(), 1, "a pass past the ask");
    assert!(keep.contains(&code("Asked::Spent => { say(&TOLD_SPENT, &spent(TRIES));")));
    assert!(keep.contains(&code("static ASKS: Asks = Asks::new();")));
}

#[test]
fn the_pass_of_the_list_keeps_the_boot_disk_alone() {
    let pass = code(BOOT_PASS);
    for never in ["settle", "refused_now", "gave_up", "selected", "other", "wait"] {
        assert!(!pass.contains(never), "the pass of the list reaches {never}");
    }
    assert_eq!(pass.matches("keep(").count(), 1);
    let keeps = "Found::Layout { places, tools, boot: true } => \
                 { return Some(keep(backend, places, tools)) }";
    assert!(pass.contains(&code(keeps)), "the list keeps a disk that is not the boot disk");
    assert!(pass.contains(&code("Found::Layout { .. } | Found::Absent => {}")));
    assert!(pass.contains(&code("Found::Refused(_) => return None,")));
    let at = |s: &str| pass.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let rows = "if !asks(usb_row, usb) || super::data_drive::is_data_drive(backend) { continue; }";
    assert!(at("let boot = partition()?;") < at(rows));
    assert!(at(rows) < at("let (found, seen) = identify(backend, Some(&boot));"));
    assert!(pass.contains(&code("let usb_row = backend.kind() == Kind::UsbMsc;")));
}
