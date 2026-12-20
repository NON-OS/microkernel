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

//! Every disk in the machine is asked whether it is the boot media, whatever
//! a previous owner or a hostile stick left on it. Here a real FAT16 boot
//! stick, with or without a partition table, has its sectors and its size
//! damaged by the byte edits of the input, and is asked with the loader's
//! own bytes and with a partition record whose fields the input chooses.
//! The answer is a yes or a no, never a panic; every read is whole sectors
//! inside the disk; the same disk answers the same way twice; and the
//! stick left whole is found.

#![no_main]

#[path = "../../tests/common/fat16_sectors.rs"]
mod fat16_sectors;
#[path = "../../tests/common/fat16_stick.rs"]
mod fat16_stick;
#[path = "../../tests/common/mem_disk.rs"]
mod mem_disk;
#[path = "sparse.rs"]
mod sparse;

use std::sync::OnceLock;

use fat16_stick::{stick, SIGNATURE};
use libfuzzer_sys::fuzz_target;
use nonos_disk::{is_boot_media, BootEvidence, BootPartition, SIGNATURE_GUID, SIGNATURE_MBR};
use nonos_disk::{TABLE_GPT, TABLE_MBR};
use sparse::Sparse;

const LOADER: &[u8] = b"MZ\x90\x00 the running loader's first bytes";

/// The two sticks, partitioned and not, each as a disk and its sectors.
fn seed() -> &'static [(Sparse, Vec<u64>); 2] {
    static SEED: OnceLock<[(Sparse, Vec<u64>); 2]> = OnceLock::new();
    SEED.get_or_init(|| {
        [true, false].map(|partitioned| {
            let m = stick(partitioned, LOADER);
            let lbas: Vec<u64> = m.written.keys().copied().collect();
            let mut d = Sparse::new(m.sectors);
            d.sectors = m.written;
            assert!(is_boot_media(&mut d.clone(), &by_loader()), "the whole stick is found");
            (d, lbas)
        })
    })
}

fn by_loader() -> BootEvidence<'static> {
    BootEvidence { partition: None, loader_size: LOADER.len() as u64, loader_head: LOADER }
}

/// A partition record from 22 bytes: number, start, size, and the table.
fn record(b: &[u8]) -> BootPartition {
    let word = |at: usize| u64::from_le_bytes(b[at..at + 8].try_into().unwrap());
    let gpt = b[20] & 1 == 1;
    let mut signature = [0u8; 16];
    signature[..4].copy_from_slice(&SIGNATURE);
    signature[4] ^= b[21];
    BootPartition {
        number: u32::from_le_bytes(b[0..4].try_into().unwrap()),
        table: if gpt { TABLE_GPT } else { TABLE_MBR },
        signature_type: if gpt { SIGNATURE_GUID } else { SIGNATURE_MBR },
        start_lba: word(4),
        size_lba: word(12),
        signature,
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    let (d, lbas) = &seed()[usize::from(mode & 1)];
    let mut d = d.clone();
    let (rec, edits) = rest.split_at(rest.len().min(22));
    if mode & 2 == 2 {
        let cut = u64::from(*rec.first().unwrap_or(&0)) * 64 + 1;
        d.total = d.total.saturating_sub(cut).max(1);
    }
    for e in edits.chunks_exact(4) {
        d.damage(lbas, e);
    }
    let ev = match rec.len() == 22 && mode & 4 == 4 {
        true => BootEvidence { partition: Some(record(rec)), ..by_loader() },
        false => by_loader(),
    };
    let first = is_boot_media(&mut d.clone(), &ev);
    assert_eq!(is_boot_media(&mut d, &ev), first, "the same disk answers the same way");
});
