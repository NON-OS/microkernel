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

//! An install over a disk that holds Windows leaves no table of Windows
//! for firmware or a repair tool to find: both GPT copies name the four
//! NONOS partitions alone, no other sector carries a GPT header, and no
//! entry of a Windows partition type is left anywhere on the disk. The
//! bytes of the old partitions are not destroyed (the installer is not a
//! secure wipe); without a table nothing reaches them.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/gpt_check.rs"]
mod gpt_check;
#[path = "common/gpt_entry.rs"]
mod gpt_entry;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/windows_disk.rs"]
mod windows_disk;

use gpt_check::header;
use nonos_disk::{install, Region, StoreImage, MIN_DISK_SECTORS};
use windows_disk::{guid_bytes, windows_disk, BASIC, ESP, MSR, RECOVERY};

const NONOS_TYPES: [&str; 4] = [
    "94FB361A-D500-4798-936B-06EB4685AA8F",
    "6F5AE6D3-8FE5-4836-BA18-819E9FACC900",
    "2FB2309E-8C9C-4DE4-A941-0161EB222B66",
    ESP,
];

const NAMES: [&str; 4] = ["NONOS-STORE", "NONOS-PLAN", "NONOS-DATA", "NONOS-ESP"];

type Row = (String, String, u64, u64, [u8; 16], u64);

/// Every field of every entry in use, so a stale one shows in any field.
fn rows(array: &[u8]) -> Vec<Row> {
    let row = |e: gpt_entry::Entry| (e.type_text, e.name, e.first, e.last, e.unique, e.attributes);
    gpt_entry::entries(array).into_iter().map(row).collect()
}

#[test]
fn the_fixture_is_a_table_firmware_reads_as_windows() {
    let disk = windows_disk(MIN_DISK_SECTORS);
    let (_, _, _, array) = header(&disk, 1);
    assert_eq!(header(&disk, MIN_DISK_SECTORS - 1).3, array);
    let kinds: Vec<String> = rows(&array).into_iter().map(|r| r.0).collect();
    assert_eq!(kinds, [ESP, MSR, BASIC, RECOVERY]);
}

#[test]
fn an_install_over_windows_leaves_none_of_its_table() {
    let f = files::files();
    for total in [MIN_DISK_SECTORS, MIN_DISK_SECTORS + 2047, (1u64 << 32) + (1 << 21)] {
        let mut disk = windows_disk(total);
        let image = files::image(&f);
        let r = install(&mut disk, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {});
        let r = r.unwrap();
        let (_, _, _, array) = header(&disk, 1);
        assert_eq!(header(&disk, total - 1).3, array, "{total}");
        let want: Vec<Row> = (Region::ALL.iter().enumerate())
            .map(|(i, &region)| {
                let x = r.layout.extent(region);
                let attributes = if region == Region::Esp { 0 } else { 1 << 1 };
                let (kind, name) = (NONOS_TYPES[i].into(), NAMES[i].into());
                (kind, name, x.first, x.last(), r.partitions[i].0, attributes)
            })
            .collect();
        assert_eq!(rows(&array), want, "the NONOS table alone on a disk of {total}");
        let headers: Vec<u64> =
            disk.written.iter().filter(|(_, s)| &s[..8] == b"EFI PART").map(|(l, _)| *l).collect();
        assert_eq!(headers, [1, total - 1], "GPT headers on a disk of {total}");
        let windows = [MSR, BASIC, RECOVERY].map(guid_bytes);
        for (lba, s) in &disk.written {
            for e in s.chunks(128) {
                assert!(!windows.iter().any(|g| e[..16] == g[..]), "a Windows entry at {lba}");
            }
        }
    }
}
