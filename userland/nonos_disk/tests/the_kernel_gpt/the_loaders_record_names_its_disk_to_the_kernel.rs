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

//! The loader's record of the partition it was read from names the disk to
//! the kernel by the ESP's GUID, as the installer wrote it; a record of an
//! MBR partition, of no partition, or of another length names none.

use crate::kernel_gpt::Which;
use crate::kernel_gpt::{boot_guid, booted, entries, header, holds, names, Booted, Entry};
use crate::mem_disk::MemDisk;
use crate::written::written;
use nonos_disk::{BootPartition, MIN_DISK_SECTORS};
use nonos_disk::{SIGNATURE_GUID, TABLE_GPT};

fn read(disk: &MemDisk, total: u64) -> Option<Vec<Entry>> {
    let h = header::parse_as(&disk.read_sectors(1, 1), total, Which::Primary)?;
    entries(&h, &disk.read_sectors(h.entries_lba, h.array_sectors() as usize))
}

#[test]
fn the_loaders_record_of_the_esp_names_the_disk() {
    let (disk, l, guid) = written(MIN_DISK_SECTORS);
    let esp = l.esp;
    let p = BootPartition {
        number: 4,
        table: TABLE_GPT,
        signature_type: SIGNATURE_GUID,
        start_lba: esp.first,
        size_lba: esp.sectors,
        signature: guid,
    };
    assert_eq!(boot_guid(&p.to_bytes()), Some(guid));
    assert!(holds(&read(&disk, MIN_DISK_SECTORS).unwrap(), &guid));
    assert_eq!(boot_guid(&BootPartition { table: 1, signature_type: 1, ..p }.to_bytes()), None);
    assert_eq!(boot_guid(&BootPartition { signature: [0; 16], ..p }.to_bytes()), None);
    assert_eq!(boot_guid(&p.to_bytes()[..39]), None);
}

/// The whole record names the disk: the entry at its index, with its GUID,
/// start and length, in the array the header believes. A disk that copies
/// the GUID alone, or holds it at another index or extent, is not named.
#[test]
fn the_record_names_the_disk_by_its_index_and_extent_too() {
    let (disk, l, guid) = written(MIN_DISK_SECTORS);
    let p = BootPartition {
        number: 4,
        table: TABLE_GPT,
        signature_type: SIGNATURE_GUID,
        start_lba: l.esp.first,
        size_lba: l.esp.sectors,
        signature: guid,
    };
    let boot = booted(&p.to_bytes()).expect("a GPT record");
    assert_eq!(
        (boot.number, boot.start, boot.sectors, boot.usb),
        (4, l.esp.first, l.esp.sectors, false)
    );
    let h = header::parse_as(&disk.read_sectors(1, 1), MIN_DISK_SECTORS, Which::Primary).unwrap();
    let array = disk.read_sectors(h.entries_lba, h.array_sectors() as usize);
    let named = |b: &Booted| names(&array, h.entries, h.entry_size, b);
    assert!(named(&boot), "the record of the ESP names the disk the installer wrote");
    assert!(!named(&Booted { number: 3, ..boot }), "the GUID at another index");
    assert!(!named(&Booted { number: 0, ..boot }));
    assert!(!named(&Booted { number: h.entries + 1, ..boot }), "past the array");
    assert!(!named(&Booted { start: l.esp.first + 1, ..boot }), "another start");
    assert!(!named(&Booted { sectors: l.esp.sectors - 1, ..boot }), "another end");
    assert!(!named(&Booted { guid: [0x5A; 16], ..boot }), "another GUID");
    assert!(!names(&array[..128 * 3], h.entries, h.entry_size, &boot), "an array cut short");
    let mut usb = p.to_bytes();
    usb[6] = 1;
    assert!(booted(&usb).is_some_and(|b| b.usb), "a stick boot");
    assert_eq!(booted(&BootPartition { number: 0, ..p }.to_bytes()), None);
    assert_eq!(booted(&BootPartition { size_lba: 0, ..p }.to_bytes()), None);
}
