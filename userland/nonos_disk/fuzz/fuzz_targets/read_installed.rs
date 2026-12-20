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

//! An installed disk with the sectors an update reads first damaged by the
//! byte edits of the input: the table at its head, the plan and key
//! sectors, the backup table at its end, and the size the device reports.
//! `read_installed` answers without a panic; it asks only for whole
//! sectors inside the size the device reported, as `BlockSink` requires,
//! whatever the table says; and a disk it would keep has every region
//! inside that size, none over another, and reads the same way again.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_disk::{install, read_installed, BlockSink, Keep, NonosImage, SinkError, SECTOR_SIZE};
use nonos_disk::{StoreImage, ENTROPY_BYTES, MIN_DISK_SECTORS};
use nonos_disk_map::{KEY_LBA, PLAN_LBA};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// A disk of `total` sectors that holds only the sectors written to it.
#[derive(Clone)]
struct Sparse {
    total: u64,
    sectors: BTreeMap<u64, [u8; SECTOR_SIZE]>,
}

impl BlockSink for Sparse {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.total)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        for (i, s) in data.chunks_exact(SECTOR_SIZE).enumerate() {
            self.sectors.insert(lba + i as u64, s.try_into().unwrap());
        }
        Ok(())
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        let n = (out.len() / SECTOR_SIZE) as u64;
        assert!(!out.is_empty() && out.len() % SECTOR_SIZE == 0, "a read of part of a sector");
        assert!(lba.checked_add(n).is_some_and(|e| e <= self.total), "a read past the disk");
        for (i, s) in out.chunks_exact_mut(SECTOR_SIZE).enumerate() {
            s.copy_from_slice(self.sectors.get(&(lba + i as u64)).unwrap_or(&[0; SECTOR_SIZE]));
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}

/// A freshly installed disk, kept to the sectors `read_installed` reads.
fn seed() -> &'static (Sparse, Vec<u64>) {
    static SEED: OnceLock<(Sparse, Vec<u64>)> = OnceLock::new();
    SEED.get_or_init(|| {
        let blob = |n: usize, s: u8| (0..n).map(|i| (i as u8).wrapping_mul(31) ^ s).collect();
        let (efi, kernel, root): (Vec<u8>, Vec<u8>, Vec<u8>) =
            (blob(70_000, 1), blob(300_000, 2), blob(186, 4));
        let image = NonosImage {
            boot_efi: &efi,
            kernel_bin: &kernel,
            boot_cfg: b"timeout=0\n",
            boot_trailer: &root,
            boot_root: &root,
            kernel_approval: None,
            floor_approval: None,
        };
        let mut d = Sparse { total: MIN_DISK_SECTORS, sectors: BTreeMap::new() };
        install(&mut d, &image, StoreImage::empty(), [7; ENTROPY_BYTES], &mut |_| {}).unwrap();
        let mut key = [0u8; SECTOR_SIZE];
        key[..8].copy_from_slice(b"NONOSDK1");
        key[8] = 2;
        d.write_at(KEY_LBA, &key).unwrap();
        assert!(matches!(read_installed(&mut d.clone()), Keep::Ready(_)), "the seed keeps");
        let total = d.total;
        let lbas: Vec<u64> = (0..34).chain([PLAN_LBA, KEY_LBA]).chain(total - 33..total).collect();
        d.sectors.retain(|lba, _| lbas.contains(lba));
        (d, lbas)
    })
}

fuzz_target!(|data: &[u8]| {
    let (seed, lbas) = seed();
    let mut d = seed.clone();
    let (head, edits) = data.split_at(data.len().min(1));
    if head.first().is_some_and(|b| b & 1 == 1) {
        let mut size = [0u8; 4];
        let n = edits.len().min(4);
        size[..n].copy_from_slice(&edits[..n]);
        d.total = d.total.wrapping_sub(u64::from(u32::from_le_bytes(size)) % d.total);
    }
    for e in edits.chunks_exact(4) {
        let at = u16::from_le_bytes([e[0], e[1]]) as usize % (lbas.len() * SECTOR_SIZE);
        let lba = lbas[at / SECTOR_SIZE];
        let sector = d.sectors.entry(lba).or_insert([0; SECTOR_SIZE]);
        sector[at % SECTOR_SIZE] = e[2];
        sector[(at + 1) % SECTOR_SIZE] ^= e[3];
    }
    let keep = read_installed(&mut d.clone());
    assert_eq!(read_installed(&mut d.clone()), keep, "the same disk reads the same way");
    let (Keep::Ready(i) | Keep::NeedsPrepare(i)) = keep else { return };
    let l = i.layout;
    let regions = [l.store, l.plan, l.data, l.esp];
    for r in regions {
        assert!(r.sectors > 0 && r.first.checked_add(r.sectors).is_some_and(|e| e <= d.total));
    }
    for (a, x) in regions.iter().enumerate() {
        for y in &regions[a + 1..] {
            assert!(x.first + x.sectors <= y.first || y.first + y.sectors <= x.first, "{l:?}");
        }
    }
});
