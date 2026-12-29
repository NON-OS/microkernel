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

//! An update reads setup's answers out of the store of the disk it updates,
//! here with the store's table and payload and the disk's size damaged by
//! the byte edits of the input. It answers without a panic and reads only
//! whole sectors inside the disk and inside its store; answers it takes
//! from the disk are at most 4096 bytes and pass setup's own check, and
//! otherwise the running boot's answers are the ones carried.

#![no_main]

#[path = "sparse.rs"]
mod sparse;

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use nonos_disk::MIN_DISK_SECTORS;
use nonos_disk::{gather, install, CarrySource, DiskAnswers, NonosImage, ENTROPY_BYTES};
use nonos_disk_map::{STORE_BASE_LBA, STORE_END_LBA};
use nonos_policy_proto::setup_record::{check_record, Answers, Name, Tier};
use sparse::Sparse;

const ANSWERS: &str = "/nonos/setup/answers";

/// A running boot that holds only setup's answers.
struct Boot(Vec<u8>);

impl CarrySource for Boot {
    fn list(&mut self, prefix: &str) -> Vec<String> {
        ANSWERS.starts_with(prefix).then(|| ANSWERS.to_string()).into_iter().collect()
    }
    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        (path == ANSWERS).then(|| self.0.clone())
    }
    fn as_laid(&mut self, _path: &str) -> bool {
        false
    }
}

fn answers(timezone: i8) -> Vec<u8> {
    let (username, qwen_tier) = (Name::new(b"ada").unwrap(), Tier::new(b"small").unwrap());
    Answers { keyboard_layout: 2, timezone, wallpaper: 3, username, qwen_tier }.encode().to_vec()
}

/// A disk installed with answers in its store, the store's sectors, and
/// the answers the disk and the running boot each hold.
fn seed() -> &'static (Sparse, Vec<u64>, Vec<u8>, Vec<u8>) {
    static SEED: OnceLock<(Sparse, Vec<u64>, Vec<u8>, Vec<u8>)> = OnceLock::new();
    SEED.get_or_init(|| {
        let (mine, boots) = (answers(-5), answers(9));
        let store = gather(&mut Boot(mine.clone())).store;
        let blob: Vec<u8> = (0..70_000u32).map(|i| (i * 31) as u8).collect();
        let image = NonosImage {
            boot_efi: &blob,
            kernel_bin: &blob,
            boot_cfg: b"timeout=0\n",
            boot_trailer: &blob[..186],
            boot_root: &blob[..186],
            kernel_approval: None,
            floor_approval: None,
            firmware: &[],
        };
        let mut d = Sparse::new(MIN_DISK_SECTORS);
        install(&mut d, &image, store, [7; ENTROPY_BYTES], &mut |_| {}).unwrap();
        d.sectors.retain(|&lba, _| (STORE_BASE_LBA..STORE_END_LBA).contains(&lba));
        d.window = STORE_BASE_LBA..STORE_END_LBA;
        let lbas: Vec<u64> = d.sectors.keys().copied().collect();
        let mut boot = Boot(boots.clone());
        let mut a = DiskAnswers::new(&mut d.clone(), &mut boot);
        assert!(a.from_disk() && a.read(ANSWERS) == Some(mine.clone()), "the seed carries");
        (d, lbas, mine, boots)
    })
}

fuzz_target!(|data: &[u8]| {
    let (seed, lbas, _, boots) = seed();
    let mut d = seed.clone();
    let (head, edits) = data.split_at(data.len().min(1));
    if head.first().is_some_and(|b| b & 1 == 1) {
        let mut size = [0u8; 4];
        let n = edits.len().min(4);
        size[..n].copy_from_slice(&edits[..n]);
        d.total = d.total.wrapping_sub(u64::from(u32::from_le_bytes(size)) % d.total);
    }
    for e in edits.chunks_exact(4) {
        d.damage(lbas, e);
    }
    let mut boot = Boot(boots.clone());
    let mut a = DiskAnswers::new(&mut d, &mut boot);
    let got = a.read(ANSWERS).expect("answers from the disk or the boot");
    if a.from_disk() {
        assert!(got.len() <= 4096 && check_record(&got).is_ok(), "{got:?}");
    } else {
        assert_eq!(&got, boots);
    }
});
