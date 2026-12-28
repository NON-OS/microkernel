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

//! A firmware package the boot partition would not hold is left out, on a
//! fresh disk and on an update into the extent the installed one already
//! has, and the install goes on with everything else; one that fits is
//! kept. Planning reads only lengths, so the oversized package is untouched
//! zeroed memory.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;

use nonos_disk::{install, FirmwareFile, Installed, NonosImage, Plan, StoreImage};
use nonos_disk::{ESP_SECTORS, MIN_DISK_SECTORS, SECTOR_SIZE};

/// Past what a one-GiB boot partition holds beside the image.
fn oversized() -> Vec<u8> {
    vec![0u8; (ESP_SECTORS * SECTOR_SIZE as u64) as usize + (64 << 20)]
}

fn plan<'a>(image: &NonosImage<'a>) -> Plan<'a> {
    Plan::new(MIN_DISK_SECTORS, image, StoreImage::empty(), entropy::ENTROPY).expect("a plan")
}

#[test]
fn a_package_too_large_for_a_fresh_disk_is_left_out() {
    let f = files::files();
    let big = oversized();
    let pkg = [
        FirmwareFile { name: "LICENCE.mediatek", data: b"terms" },
        FirmwareFile { name: "WIFI_RAM_CODE_MT7961_1.bin", data: &big },
    ];
    let p = plan(&NonosImage { firmware: &pkg, ..files::image(&f) });
    assert!(!p.carries_firmware(), "the package is left out");
    assert_eq!(
        p.image.total_bytes(),
        files::image(&f).total_bytes(),
        "the rest of the image is kept"
    );
    assert_eq!(p.layout.total_sectors, MIN_DISK_SECTORS);
}

#[test]
fn a_package_that_fits_is_kept() {
    let f = files::files();
    let pkg = [FirmwareFile { name: "LICENCE.mediatek", data: b"terms" }];
    let p = plan(&NonosImage { firmware: &pkg, ..files::image(&f) });
    assert!(p.carries_firmware());
    assert_eq!(p.image.firmware, &pkg[..]);
}

#[test]
fn an_image_too_large_without_the_package_is_still_refused() {
    let f = files::files();
    let big = oversized();
    let pkg = [FirmwareFile { name: "LICENCE.mediatek", data: b"terms" }];
    let image = NonosImage { kernel_bin: &big, firmware: &pkg, ..files::image(&f) };
    let r = Plan::new(MIN_DISK_SECTORS, &image, StoreImage::empty(), entropy::ENTROPY);
    assert!(r.is_err(), "leaving the package out is no reason to drop the kernel");
}

#[test]
fn an_update_leaves_out_a_package_its_boot_partition_would_not_hold() {
    let f = files::files();
    let mut disk = mem_disk::MemDisk::new(MIN_DISK_SECTORS);
    let r =
        install(&mut disk, &files::image(&f), StoreImage::empty(), entropy::ENTROPY, &mut |_| {})
            .unwrap();
    let found = Installed { layout: r.layout, disk: r.disk_guid, partitions: r.partitions };
    let big = oversized();
    let pkg = [FirmwareFile { name: "WIFI_RAM_CODE_MT7961_1.bin", data: &big }];
    let image = NonosImage { firmware: &pkg, ..files::image(&f) };
    let p = Plan::keep(&found, &image, StoreImage::empty(), entropy::ENTROPY).expect("a plan");
    assert!(!p.carries_firmware());
    assert_eq!(p.layout.esp, found.layout.esp, "the boot partition keeps its extent");
    let small = [FirmwareFile { name: "LICENCE.mediatek", data: b"terms" }];
    let image = NonosImage { firmware: &small, ..files::image(&f) };
    let p = Plan::keep(&found, &image, StoreImage::empty(), entropy::ENTROPY).expect("a plan");
    assert!(p.carries_firmware(), "one it holds goes in");
}
