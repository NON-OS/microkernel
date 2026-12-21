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

//! A removal clears what makes an installed disk boot and open as NØNOS:
//! both tables, the head of the ESP, the store header, the plan and key
//! header, the data volume's header ring. Every other sector is as the
//! install left it, since a removal is not a wipe, and the disk takes an
//! install again. At the minimum size, just above it, and past 2 TiB.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;

use nonos_disk::{install, read_installed, removal, remove, Keep, StoreImage, MIN_DISK_SECTORS};

#[test]
fn a_removal_clears_an_installed_disk_and_nothing_else() {
    let f = files::files();
    for total in [MIN_DISK_SECTORS, MIN_DISK_SECTORS + 2047, (1u64 << 32) + (1 << 21)] {
        let mut disk = mem_disk::MemDisk::new(total);
        let image = files::image(&f);
        install(&mut disk, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {}).unwrap();
        let before = disk.written.clone();
        let runs = removal(&mut disk).unwrap().runs;
        let removed = remove(&mut disk).unwrap();
        let in_runs = |lba: u64| runs.iter().any(|&(at, n)| (at..at + n).contains(&lba));
        for (lba, sector) in &disk.written {
            if in_runs(*lba) {
                assert!(sector.iter().all(|&b| b == 0), "sector {lba} cleared on {total}");
            } else {
                assert_eq!(Some(sector), before.get(lba), "sector {lba} kept on {total}");
            }
        }
        let cleared: u64 = runs.iter().map(|&(_, n)| n).sum();
        assert_eq!(removed.sectors_cleared, cleared);
        assert!(cleared < 400, "{cleared} sectors: a removal is not a wipe");
        assert!(matches!(read_installed(&mut disk), Keep::No(_)), "no NONOS left on {total}");
        assert!(removal(&mut disk).is_err(), "a removed disk is not removed twice");
        install(&mut disk, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {}).unwrap();
    }
}
