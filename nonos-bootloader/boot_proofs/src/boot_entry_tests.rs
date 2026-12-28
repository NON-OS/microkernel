// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The loader's own Boot#### entry (NKA-2026-006): the load option it
//! writes, the one move it makes in BootOrder, and the rule for which
//! option is its own. Firmware measures every option it tries into PCR 4,
//! so these decide whether an installed disk starts each boot with the one
//! PCR 4 its approvals cover.

use crate::boot_entry::boot_order::{boot_name, boot_number, bytes, free_number, parse, prepend};
use crate::boot_entry::load_option::{encode, file_path_list, DESCRIPTION, LOAD_OPTION_ACTIVE};
use crate::boot_entry::own_rule::{boots_own, choose, plan, why_create, Found, Plan};
use crate::boot_entry::record::{record, records_path, RECORD_LEN};

fn node(ty: u8, sub: u8, data: &[u8]) -> Vec<u8> {
    let mut n = vec![ty, sub];
    n.extend_from_slice(&((4 + data.len()) as u16).to_le_bytes());
    n.extend_from_slice(data);
    n
}

const END: [u8; 4] = [0x7F, 0xFF, 4, 0];

/// PciRoot(0)/Pci(4,0)/NVMe(1)/HD(1,GPT,...)/\EFI\BOOT\BOOTX64.EFI.
fn own() -> Vec<u8> {
    let mut p = node(0x02, 0x01, &[0x41, 0xD0, 0x0A, 0x03, 0, 0, 0, 0]);
    p.extend(node(0x01, 0x01, &[0, 4]));
    p.extend(node(0x03, 0x17, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    p.extend(hard_drive_on());
    p.extend_from_slice(&END);
    p
}

fn hard_drive_on() -> Vec<u8> {
    let mut hd = node(0x04, 0x01, &[0x11; 38]);
    let file: Vec<u8> =
        "\\EFI\\BOOT\\BOOTX64.EFI\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    hd.extend(node(0x04, 0x04, &file));
    hd
}

#[test]
fn the_load_option_is_active_named_nonos_and_boots_the_path_given() {
    let path = own();
    let option = encode(&DESCRIPTION, &path).expect("fits");
    assert_eq!(u32::from_le_bytes(option[..4].try_into().unwrap()), LOAD_OPTION_ACTIVE);
    assert_eq!(u16::from_le_bytes([option[4], option[5]]) as usize, path.len());
    let name: Vec<u16> =
        option[6..18].chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    assert_eq!(String::from_utf16(&name[..5]).unwrap(), "NØNOS");
    assert_eq!(name[5], 0, "terminated");
    assert_eq!(file_path_list(&option), Some(&path[..]));
    assert_eq!(&option[18..], &path[..], "no optional data");
}

#[test]
fn a_malformed_option_has_no_path() {
    let option = encode(&DESCRIPTION, &own()).unwrap();
    assert_eq!(file_path_list(&option[..5]), None, "too short");
    assert_eq!(file_path_list(&option[..option.len() - 1]), None, "list cut short");
    assert_eq!(file_path_list(&[1, 0, 0, 0, 4, 0, 0x41, 0]), None, "description never ends");
    assert_eq!(encode(&DESCRIPTION, &vec![0; 70_000]), None, "a path the length field cannot hold");
}

#[test]
fn prepending_puts_the_entry_first_once_and_keeps_every_other_in_its_place() {
    assert_eq!(prepend(&[], 7), vec![7]);
    assert_eq!(prepend(&[1, 2, 3], 7), vec![7, 1, 2, 3]);
    assert_eq!(prepend(&[1, 7, 3], 7), vec![7, 1, 3], "once, whatever the order held");
    assert_eq!(prepend(&[7, 1], 7), vec![7, 1]);
    let order = [0x0003, 0x0001, 0x0102];
    assert_eq!(parse(&bytes(&order)), order);
    assert_eq!(parse(&[1, 0, 2]), vec![1], "a trailing odd byte is not an option");
}

#[test]
fn a_new_option_takes_the_lowest_free_number_and_its_name_in_upper_case_hex() {
    assert_eq!(free_number(&[]), Some(0));
    assert_eq!(free_number(&[0, 1, 3]), Some(2));
    let all: Vec<u16> = (0..=u16::MAX).collect();
    assert_eq!(free_number(&all), None);
    let name = boot_name(0x00AF);
    assert_eq!(String::from_utf16(&name[..8]).unwrap(), "Boot00AF");
    assert_eq!(name[8], 0);
    for n in [0, 1, 0x00AF, 0xFFFF] {
        assert_eq!(boot_number(&boot_name(n)), Some(n));
    }
    let lower: Vec<u16> = "Boot00af".encode_utf16().collect();
    assert_eq!(boot_number(&lower), None, "lower case hex names no option");
    let other: Vec<u16> = "BootOrder".encode_utf16().collect();
    assert_eq!(boot_number(&other), None);
    let next: Vec<u16> = "BootNext".encode_utf16().collect();
    assert_eq!(boot_number(&next), None);
}

#[test]
fn an_option_boots_this_loader_by_its_full_path_or_its_hard_drive_short_form() {
    let own = own();
    assert!(boots_own(&own, &own), "the full path");
    let mut short = hard_drive_on();
    short.extend_from_slice(&END);
    assert!(boots_own(&short, &own), "from the hard drive node on");
    let mut with_more = own.clone();
    with_more.extend_from_slice(&END);
    assert!(boots_own(&with_more, &own), "a second path in the list is not read");
}

#[test]
fn another_systems_option_or_a_bare_disk_is_not_this_loaders() {
    let own = own();
    let mut other_file = node(0x04, 0x01, &[0x11; 38]);
    let file: Vec<u8> =
        "\\EFI\\other\\grubx64.efi\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    other_file.extend(node(0x04, 0x04, &file));
    other_file.extend_from_slice(&END);
    assert!(!boots_own(&other_file, &own), "another loader on the same partition");
    let mut bare = own[..own.len() - 4 - hard_drive_on().len()].to_vec();
    bare.extend_from_slice(&END);
    assert!(!boots_own(&bare, &own), "the disk alone, as firmware lists removable media");
    assert!(!boots_own(&[], &own));
    assert!(!boots_own(&[0x04, 0x01, 2, 0], &own), "a node shorter than its header");
    assert!(!boots_own(&own[..own.len() - 4], &own), "no End node");
}

#[test]
fn the_entry_is_created_and_placed_once_and_after_the_record_nothing_is_written() {
    let theirs = |ordered| Some(Found { number: 4, ours: false, ordered, first: false });
    assert_eq!(plan(false, None), Plan::CreateAndPlace, "the first boot from the disk");
    assert_eq!(
        plan(false, theirs(true)),
        Plan::Mark(4),
        "an option already boots it: the order is left alone"
    );
    assert_eq!(
        plan(false, theirs(false)),
        Plan::Mark(4),
        "another's option left out of the order stays out"
    );
    assert_eq!(plan(true, None), Plan::Nothing, "the person removed it: it stays removed");
    assert_eq!(
        plan(true, theirs(true)),
        Plan::Nothing,
        "the person moved another first: no reorder"
    );
}

/// A reset between the option and the order left the loader's own option
/// out of BootOrder; the next boot found it and recorded it as placed, so
/// the firmware never tried it again.
#[test]
fn an_own_option_a_reset_left_out_of_the_order_is_put_first_before_the_record() {
    let ours = |ordered| Some(Found { number: 7, ours: true, ordered, first: false });
    assert_eq!(plan(false, ours(false)), Plan::Place(7));
    assert_eq!(plan(false, ours(true)), Plan::Mark(7), "in the order: only recorded");
    assert_eq!(plan(true, ours(false)), Plan::Nothing, "once recorded, never rewritten");
}

const PLACE: &str = include_str!("../../src/boot_entry/place.rs");

/// An entry that boots this loader and comes first is what a create would
/// leave: nothing is written, the record included.
#[test]
fn an_entry_already_first_writes_nothing_at_all() {
    for ours in [true, false] {
        let first = Some(Found { number: 3, ours, ordered: true, first: true });
        assert_eq!(plan(false, first), Plan::Nothing, "ours: {ours}");
    }
    let later = Some(Found { number: 3, ours: true, ordered: true, first: false });
    assert_eq!(plan(false, later), Plan::Mark(3), "named but not first: the person chose");
}

/// Of several options that boot this loader, the one first in BootOrder is
/// the one planned from, so a stale second copy does not cause a write.
#[test]
fn the_option_first_in_the_order_is_the_one_planned_from() {
    let stale = Found { number: 1, ours: true, ordered: false, first: false };
    let placed = Found { number: 3, ours: true, ordered: true, first: true };
    assert_eq!(choose(&[stale, placed]), Some(placed));
    assert_eq!(plan(false, choose(&[stale, placed])), Plan::Nothing);
    assert_eq!(choose(&[stale]), Some(stale));
    assert_eq!(choose(&[]), None);
}

/// A disk that started before said "created": the record and the options
/// live in the firmware, so the line says which of the two it was.
#[test]
fn a_create_says_why_no_record_was_found() {
    assert!(why_create(None).contains("no record of an earlier boot"));
    assert!(why_create(Some(&[0u8; RECORD_LEN])).contains("another device path"));
    assert_ne!(why_create(None), why_create(Some(&[])));
    assert!(PLACE.contains("why_create(stored.as_deref())"));
    assert!(PLACE.contains("&format!(\"created and placed first: {why}\")"));
    assert!(PLACE.contains("\"placed first: a reset had left it out of the boot order\""));
    assert!(PLACE.contains("plan(recorded, choose(&found))"));
}

/// Each write is read back before the next, the record comes last, and no
/// option or variable of the firmware is removed.
#[test]
fn the_entry_is_written_then_read_back_and_recorded_last_and_nothing_is_removed() {
    let create =
        &PLACE[PLACE.find("fn create_and_place").unwrap()..PLACE.find("fn place(").unwrap()];
    let write = create.find("vars::write_boot_option(rt, number, &option)").unwrap();
    let back =
        create.find("vars::boot_option(rt, number).as_deref() == Some(&option[..])").unwrap();
    assert!(write < back && back < create.find("place(st, own, number, &format!(").unwrap());
    let place = &PLACE[PLACE.find("fn place(").unwrap()..];
    let order = place.find("vars::write_boot_order(rt, &bytes(&order))").unwrap();
    let read = place.find("parse(&vars::boot_order(rt)).first() == Some(&number)").unwrap();
    let record = place.find("vars::write_record(rt, &record(number, own))").unwrap();
    assert!(order < read && read < record);
    assert!(!PLACE.contains("delete"), "nothing is removed");
    assert!(PLACE.contains("let ours = mine.as_deref() == Some(&option[..]);"));
}

#[test]
fn the_record_answers_for_the_path_it_was_made_for_alone() {
    let own = own();
    let stored = record(9, &own);
    assert_eq!(stored.len(), RECORD_LEN);
    assert_eq!(u16::from_le_bytes([stored[0], stored[1]]), 9);
    assert!(records_path(&stored, &own));
    let mut other_disk = own.clone();
    other_disk[20] ^= 1;
    assert!(
        !records_path(&stored, &other_disk),
        "the same loader installed to another disk places its own entry"
    );
    assert!(
        !records_path(&stored[..RECORD_LEN - 1], &own),
        "a record of another length is not this one"
    );
    assert!(!records_path(&9u16.to_le_bytes(), &own), "a bare option number records no path");
}
