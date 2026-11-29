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

//! The floor shadow on the disk (NKA-2026-006): where the loader looks for
//! the key header, and that what the kernel writes is what the loader reads.

use crate::loader::floor_shadow::{key_lba, shadow, FIXED_PLAN_LBA, NONOS_PLAN};

#[path = "../../../src/fs/blockfs_volume/shadow_field.rs"]
mod kernel;

fn entry(type_guid: [u8; 16], first: u64, last: u64) -> Vec<u8> {
    let mut e = vec![0u8; 128];
    e[..16].copy_from_slice(&type_guid);
    e[32..40].copy_from_slice(&first.to_le_bytes());
    e[40..48].copy_from_slice(&last.to_le_bytes());
    e
}

#[test]
fn the_key_header_follows_the_plan_partition_or_the_fixed_plan() {
    assert_eq!(key_lba(&[], 0), Some(FIXED_PLAN_LBA + 1), "no GPT");
    let other = entry([7; 16], 2048, 4095);
    assert_eq!(key_lba(&other, 128), Some(FIXED_PLAN_LBA + 1), "no plan partition");
    let mut table = other.clone();
    table.extend(entry(NONOS_PLAN, 300_000, 300_015));
    assert_eq!(key_lba(&table, 128), Some(300_001));
    table.extend(entry(NONOS_PLAN, 400_000, 400_015));
    assert_eq!(key_lba(&table, 128), None, "two plans name none");
    assert_eq!(key_lba(&entry(NONOS_PLAN, 9, 9), 128), None, "a plan with no room for the key");
}

fn key_header() -> [u8; 512] {
    let mut s = [0u8; 512];
    s[..8].copy_from_slice(b"NONOSDK1");
    s[8] = 3;
    s[56..116].fill(0xAB);
    s
}

#[test]
fn what_the_kernel_records_the_loader_reads_and_nothing_else_moves() {
    let s = key_header();
    assert_eq!(shadow(&s), None, "a key header without a shadow");
    let raised = kernel::raised(&s, 5).expect("raised from none");
    assert_eq!(shadow(&raised), Some(5));
    assert_eq!(kernel::shadow_of(&raised), Some(5));
    assert_eq!(&raised[..116], &s[..116], "the sealed key and its associated data are untouched");
    assert_eq!(&raised[128..], &s[128..], "the handover record is untouched");
    assert!(kernel::raised(&raised, 5).is_none(), "an equal index writes nothing");
    assert!(kernel::raised(&raised, 4).is_none(), "the shadow is never lowered");
    assert_eq!(shadow(&kernel::raised(&raised, 9).unwrap()), Some(9));
}

#[test]
fn a_sector_that_is_no_key_header_holds_no_shadow() {
    let mut s = kernel::raised(&key_header(), 5).unwrap();
    s[0] ^= 1;
    assert_eq!(shadow(&s), None);
    assert!(kernel::raised(&[0u8; 512], 5).is_none(), "the kernel writes none into a blank sector");
}
