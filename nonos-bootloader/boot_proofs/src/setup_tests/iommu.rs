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

//! The IOMMU the firmware lists: the root table the RSDP names, and the two
//! signatures that count.

use crate::setup::iommu::{entries, names_iommu, root_of};

fn rsdp(revision: u8, rsdt: u32, xsdt: u64) -> [u8; 36] {
    let mut r = [0u8; 36];
    r[..8].copy_from_slice(b"RSD PTR ");
    r[15] = revision;
    r[16..20].copy_from_slice(&rsdt.to_le_bytes());
    r[24..32].copy_from_slice(&xsdt.to_le_bytes());
    r
}

#[test]
fn the_wide_root_is_read_only_from_revision_two() {
    assert_eq!(root_of(&rsdp(2, 0x1000, 0x2000)), Some((0x2000, 8)));
    assert_eq!(root_of(&rsdp(0, 0x1000, 0x2000)), Some((0x1000, 4)));
    assert_eq!(root_of(&rsdp(2, 0x1000, 0)), Some((0x1000, 4)));
    assert_eq!(root_of(&rsdp(2, 0, 0)), None);
    let mut bad = rsdp(2, 1, 1);
    bad[0] = b'X';
    assert_eq!(root_of(&bad), None);
}

#[test]
fn a_length_shorter_than_a_header_lists_nothing_and_a_wild_one_is_bounded() {
    assert_eq!((entries(35, 8), entries(36, 8), entries(52, 8), entries(52, 4)), (0, 0, 2, 4));
    assert_eq!(entries(u32::MAX, 4), 256);
    assert_eq!(entries(100, 0), 0);
}

#[test]
fn only_dmar_and_ivrs_name_an_iommu() {
    assert!(names_iommu([*b"FACP", *b"DMAR"].into_iter()));
    assert!(names_iommu([*b"IVRS"].into_iter()));
    assert!(!names_iommu([*b"FACP", *b"APIC", *b"MCFG"].into_iter()));
}
