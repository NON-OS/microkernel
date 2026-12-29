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

//! Which rows the pass of the toolchain list asks
//! (src/hardware/block_device/boot_rule.rs): a stick holding a copy of the
//! boot partition GUID is never asked on a boot from an internal disk.

use super::boot_rule::asks;
use crate::proofs_8::transport_takeover::text::{between, code, tail as to_end};

#[test]
fn a_stick_is_asked_only_on_a_stick_boot() {
    assert!(!asks(true, false), "a stick kept on a boot from an internal disk");
    assert!(asks(true, true));
}

#[test]
fn an_internal_disk_is_asked_only_when_the_loader_did_not_come_through_usb() {
    assert!(asks(false, false));
    assert!(!asks(false, true), "an internal copy kept on a stick boot");
}

const IDENTIFY: &str = include_str!("../../../../../src/hardware/block_device/identify.rs");
const BOOTED: &str = include_str!("../../../../../src/hardware/block_device/booted.rs");
const READ: &str = include_str!("../../../../../src/hardware/block_device/gpt/read.rs");

/// The one place a disk becomes the boot disk, for selected() and for the
/// pass of the list alike: the whole record matched, and the row of the
/// kind the loader came through.
#[test]
fn the_boot_disk_is_named_by_the_whole_record_and_its_kind() {
    let id = code(IDENTIFY);
    let boot = "let boot = boot.is_some_and(|b| named_boot && holds(&entries, &b.guid) \
                && asks(usb_row, b.usb));";
    let table = "let (layout, named_boot) = match gpt::table(backend, sectors, boot) {";
    assert!(id.contains(&code(table)));
    let read = code(READ);
    let names = "named = boot.is_some_and(|boot| names(&a, h.entries, h.entry_size, boot));";
    assert!(read.contains(&code(names)), "the boot disk is named without its index and extent");
    // A table laid in blocks names the boot disk by the same words, over
    // the array blocks.rs told in sectors from the header it held.
    assert_eq!(read.matches("names(&a,").count(), 2, "a third way to name the boot disk");
    let blocks = between(READ, "fn in_blocks(", "fn held(");
    // The loader counts in the blocks of the disk: the record is told in the
    // sectors of the table, whole or not at all, before the two are held up.
    let record = "let boot = boot.and_then(|b| { \
                  let (start, sectors) = record_in_sectors(b.start, b.sectors, per)?; \
                  Some(Booted { start, sectors, ..*b }) });";
    let held =
        "named = boot.as_ref().is_some_and(|boot| names(&a, h.entries, h.entry_size, boot));";
    let (told_at, held_at) = (blocks.find(&code(record)), blocks.find(&code(held)));
    assert!(told_at.is_some() && told_at < held_at, "a record in blocks held up to sectors");
    let told = "let a = if h.entries_lba == primary_array { pa.clone() } else { ka.clone() };";
    assert!(blocks.contains(&code(told)), "a table in blocks names over another array");
    assert!(to_end(READ, "fn held(").contains(&code("Ok(in_sectors(h, &raw[..bytes], per))")));
    let tail = "Ok(a) })?; Ok((table, named)) }";
    assert!(
        between(READ, "pub(crate) fn table(", "fn array(").ends_with(&code(tail)),
        "another array"
    );
    assert!(id.contains(&code(boot)), "a disk is the boot disk on less than the record");
    assert!(id.contains(&code("let usb_row = backend.kind() == Kind::UsbMsc;")));
    assert_eq!(id.matches("holds(").count(), 1, "a second way to the boot disk");
    let part = "pub(super) fn partition() -> Option<Booted> { \
                BOOT.call_once(read).as_ref().and_then(|r| booted(r)) }";
    assert!(code(BOOTED).contains(&code(part)), "the kernel reads the GUID alone");
}
