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

//! The firmware package the running medium carried, on the installed disk:
//! every file and the licence under `EFI/nonos/firmware/mediatek`, byte for
//! byte under the name the loader opens it by, read back by the FAT
//! specification (`common/fat_check`). A medium with no package installs
//! the boot partition it always did.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/fat_check/mod.rs"]
mod fat_check;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;

use nonos_disk::{install, FirmwareFile, NonosImage, StoreImage, FIRMWARE_NAMES, MIN_DISK_SECTORS};

const DIR: &str = "/EFI/nonos/firmware/mediatek";

fn package() -> Vec<(&'static str, Vec<u8>)> {
    FIRMWARE_NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| (*n, (0..40_000 + i * 977).map(|b| (b * 31 + i) as u8).collect()))
        .collect()
}

fn esp(image: &NonosImage<'_>) -> fat_check::Volume {
    let mut disk = mem_disk::MemDisk::new(MIN_DISK_SECTORS);
    let r = install(&mut disk, image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {}).unwrap();
    let esp = r.layout.esp;
    let v = fat_check::check(&disk, esp.first);
    assert_eq!((v.boot.total, v.boot.hidden as u64), (esp.sectors, esp.first), "over its extent");
    v
}

#[test]
fn every_file_and_the_licence_land_where_the_loader_reads_them() {
    let f = files::files();
    let pkg = package();
    let named: Vec<FirmwareFile<'_>> =
        pkg.iter().map(|(n, d)| FirmwareFile { name: n, data: d }).collect();
    let v = esp(&NonosImage { firmware: &named, ..files::image(&f) });
    for (name, data) in &pkg {
        let got = v.files.get(&format!("{DIR}/{name}"));
        assert_eq!(got, Some(data), "{name} under {DIR}");
    }
    assert!(v.files.contains_key(&format!("{DIR}/LICENCE.mediatek")));
    let sum: usize = pkg.iter().map(|(_, d)| d.len()).sum();
    let in_use = v.used * v.boot.sectors_per_cluster * 512;
    assert!(in_use >= sum as u64, "{in_use} bytes in use, the package alone is {sum}");
    assert!(v.dirs.iter().any(|d| d == DIR), "dirs: {:?}", v.dirs);
}

#[test]
fn a_medium_with_no_package_lays_no_firmware_folder() {
    let f = files::files();
    let v = esp(&files::image(&f));
    assert_eq!(v.dirs, ["/EFI", "/EFI/BOOT", "/EFI/nonos"]);
    assert!(!v.files.keys().any(|p| p.contains("firmware")));
}

#[test]
fn the_files_the_medium_had_are_the_files_the_disk_gets() {
    let f = files::files();
    let pkg = package();
    let some: Vec<FirmwareFile<'_>> =
        pkg.iter().skip(6).map(|(n, d)| FirmwareFile { name: n, data: d }).collect();
    let v = esp(&NonosImage { firmware: &some, ..files::image(&f) });
    let laid: Vec<&str> =
        v.files.keys().filter_map(|p| p.strip_prefix(&format!("{DIR}/"))).collect();
    let mut want: Vec<&str> = FIRMWARE_NAMES[6..].to_vec();
    want.sort();
    assert_eq!(laid, want, "only what the medium carried, nothing added");
}

#[test]
fn the_image_size_counts_the_package() {
    let f = files::files();
    let pkg = package();
    let named: Vec<FirmwareFile<'_>> =
        pkg.iter().map(|(n, d)| FirmwareFile { name: n, data: d }).collect();
    let bare = files::image(&f);
    let with = NonosImage { firmware: &named, ..bare };
    let sum: usize = pkg.iter().map(|(_, d)| d.len()).sum();
    assert_eq!(with.total_bytes(), bare.total_bytes() + sum as u64);
    assert_eq!(with.without_firmware().total_bytes(), bare.total_bytes());
}
