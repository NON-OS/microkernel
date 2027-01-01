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

//! A write lands inside the store, the plan or the data partition of the kept
//! disk, or not at all.

use alloc::vec;

use super::blocks::disk_of;
use super::build::Part;
use crate::hardware::block_device::drive::{asked, image, Answer};
use crate::hardware::block_device::gpt::places::{NONOS_DATA, NONOS_PLAN, NONOS_STORE};
use crate::hardware::block_device::kept::keep;
use crate::hardware::block_device::write::write;
use crate::hardware::block_device::BlockDeviceError as E;

/// In blocks of 4096 bytes, on a disk of 1024 of them.
const PARTS: [Part; 3] = [(NONOS_STORE, 40, 59), (NONOS_PLAN, 60, 60), (NONOS_DATA, 61, 500)];
const SECTORS: u64 = 8192;
/// The parts of `PARTS` in sectors, first and end.
const INSIDE: [(u64, u64); 3] = [(320, 480), (480, 488), (488, 4008)];

/// Keep a drive of 4096-byte blocks that holds another system, as the block
/// layer does; `boot`: the loader came from it.
fn kept(boot: bool) {
    let mut disk = disk_of(8, &PARTS);
    disk[320 * 512..][..8].copy_from_slice(b"NONOSTR1");
    let Answer::Kept { places, tools, .. } = asked(&disk, true, None) else { panic!("not kept") };
    keep(Some((places, tools, boot)));
}

fn inside(lba: u64, bytes: usize) -> bool {
    let end = u128::from(lba) + (bytes.div_ceil(512).max(1)) as u128;
    INSIDE.iter().any(|&(first, stop)| lba >= first && end <= u128::from(stop))
}

#[test]
fn every_sector_outside_the_three_partitions_is_refused() {
    kept(true);
    let before = image(|i| i.clone());
    for bytes in [512, 1024, 4096, 128 * 1024] {
        let data = vec![0xA5; bytes];
        for lba in 0..SECTORS + 8 {
            let want = if inside(lba, bytes) { Ok(()) } else { Err(E::AccessDenied) };
            assert_eq!(write(lba, &data), want, "{bytes} bytes at {lba}");
        }
    }
    let after = image(|i| i.clone());
    for lba in 0..SECTORS as usize {
        let same = before[lba * 512..][..512] == after[lba * 512..][..512];
        assert_eq!(same, !inside(lba as u64, 512), "sector {lba}");
    }
}

#[test]
fn a_write_whose_end_is_past_64_bits_is_refused() {
    kept(true);
    for back in 0..9 {
        for bytes in [0, 1, 512, 4096] {
            assert_eq!(write(u64::MAX - back, &vec![0; bytes]), Err(E::AccessDenied));
        }
    }
    assert_eq!(write(319, &[]), Err(E::AccessDenied), "no bytes, before the store");
    assert_eq!(write(4008, &[]), Err(E::AccessDenied), "no bytes, at the end of the data");
    assert_eq!(write(487, &[0; 513]), Err(E::AccessDenied), "one byte past the plan");
}

#[test]
fn a_table_changed_after_the_disk_was_kept_opens_nothing() {
    kept(true);
    let moved: [Part; 1] = [(NONOS_DATA, 6, 500)];
    image(|i| *i = disk_of(8, &moved));
    let before = image(|i| i.clone());
    for lba in (0..320).chain(4008..SECTORS) {
        assert_eq!(write(lba, &[0xA5; 512]), Err(E::AccessDenied), "{lba}");
    }
    assert!(image(|i| *i == before));
}

#[test]
fn a_disk_with_another_system_is_only_read_until_the_boot_came_from_it() {
    kept(false);
    let before = image(|i| i.clone());
    for lba in 0..SECTORS {
        assert_eq!(write(lba, &[0xA5; 512]), Err(E::ReadOnly), "{lba}");
    }
    assert!(image(|i| *i == before));
}

#[test]
fn no_disk_kept_takes_no_write() {
    keep(None);
    assert_eq!(write(320, &[0; 512]), Err(E::Dead));
}
