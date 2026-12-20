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

//! An install writes only where its regions are: the protective MBR and
//! primary table, the store, the plan and key header, the ESP and the backup
//! table, and inside the data volume its header ring alone. The rest of the
//! data volume, where the encrypted contents go, is left as it was; the
//! kernel formats the volume under a TPM key on the first boot. Every write
//! lies inside the disk. At the minimum size, just above it, and past 2 TiB.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;

use nonos_disk::{install, StoreImage, MIN_DISK_SECTORS};
use nonos_disk_map::HEADER_RING_SECTORS;

#[test]
fn an_install_writes_only_inside_its_regions() {
    let f = files::files();
    for total in [MIN_DISK_SECTORS, MIN_DISK_SECTORS + 2047, (1u64 << 32) + (1 << 21)] {
        let mut disk = mem_disk::MemDisk::new(total);
        let image = files::image(&f);
        let r = install(&mut disk, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {});
        let l = r.unwrap().layout;
        let ring = l.data.first..l.data.first + HEADER_RING_SECTORS;
        let allowed = |lba: u64| {
            lba < 34
                || (l.store.first..=l.store.last()).contains(&lba)
                || (l.plan.first..=l.plan.last()).contains(&lba)
                || ring.contains(&lba)
                || (l.esp.first..=l.esp.last()).contains(&lba)
                || (l.backup_array_lba..=l.backup_header_lba).contains(&lba)
        };
        let stray: Vec<u64> = disk.written.keys().copied().filter(|&s| !allowed(s)).collect();
        assert!(stray.is_empty(), "{} sectors outside the regions on {total}", stray.len());
        let body = disk.written.range(ring.end..=l.data.last()).count();
        assert_eq!(body, 0, "the body of the data volume is left for the kernel on {total}");
        assert!(disk.written.keys().all(|&s| s < total));
    }
}
