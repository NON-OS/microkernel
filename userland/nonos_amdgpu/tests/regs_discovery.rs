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

//! The discovery binary header and where it lies; GC registers resolved
//! through the bases of the discovery.

use nonos_amdgpu::regs::*;

/// A binary of `size` bytes with a correct checksum.
fn binary(size: u16) -> Vec<u8> {
    let mut b: Vec<u8> = (0..size as usize).map(|i| (i * 37 + 11) as u8).collect();
    b[..4].copy_from_slice(&BINARY_SIGNATURE.to_le_bytes());
    b[4..6].copy_from_slice(&1u16.to_le_bytes());
    b[6..8].copy_from_slice(&0u16.to_le_bytes());
    b[10..12].copy_from_slice(&size.to_le_bytes());
    let sum = b[10..].iter().fold(0u16, |s, x| s.wrapping_add(*x as u16));
    b[8..10].copy_from_slice(&sum.to_le_bytes());
    b
}

#[test]
fn a_well_formed_header_parses() {
    let h = binary_header(&binary(300)).expect("header");
    assert_eq!((h.version_major, h.version_minor, h.size), (1, 0, 300));
}

#[test]
fn every_single_byte_change_after_the_checksum_is_caught() {
    let good = binary(256);
    for at in 12..good.len() {
        for delta in 1..=255u8 {
            let mut b = good.clone();
            b[at] = b[at].wrapping_add(delta);
            assert!(matches!(binary_header(&b), Err(DiscoveryRefusal::Checksum { .. })), "byte {at}");
        }
    }
}

#[test]
fn every_truncation_is_refused() {
    let good = binary(64);
    for len in 0..good.len() {
        let got = binary_header(&good[..len]);
        let want = if len < 12 { DiscoveryRefusal::Short { have: len } } else { DiscoveryRefusal::SizeBeyond { size: 64, have: len } };
        assert_eq!(got, Err(want), "len {len}");
    }
}

#[test]
fn a_wrong_signature_or_size_is_refused() {
    let mut b = binary(64);
    b[0] ^= 1;
    assert_eq!(binary_header(&b), Err(DiscoveryRefusal::Signature { found: BINARY_SIGNATURE ^ 1 }));
    for size in 0..12u16 {
        let mut b = binary(64);
        b[10..12].copy_from_slice(&size.to_le_bytes());
        assert_eq!(binary_header(&b), Err(DiscoveryRefusal::SizeTooSmall { size }));
    }
}

#[test]
fn the_binary_lies_64_kib_below_the_end_of_vram() {
    assert_eq!(table_offset(16 << 10), Ok((16u64 << 30) - (64 << 10)));
    assert_eq!(table_offset(1), Ok((1 << 20) - (64 << 10)));
    assert_eq!(table_offset(0), Err(DiscoveryRefusal::NoVram));
    assert_eq!(table_offset(u32::MAX), Err(DiscoveryRefusal::DeviceGone));
    assert_eq!(table_offset(u32::MAX - 1), Ok(((u32::MAX as u64 - 1) << 20) - TMR_OFFSET));
}

#[test]
fn gc_registers_resolve_through_their_segment_base() {
    let bases = [0x1260u32, 0xa000, 0x1c000];
    assert_eq!(resolve(GRBM_STATUS, &bases), Ok(Reg(0x1260 + 0x0da4)));
    assert_eq!(resolve(GRBM_SOFT_RESET, &bases).map(|r| r.byte()), Ok((0x1260 + 0x0da8) * 4));
    assert_eq!(resolve(GRBM_STATUS, &[]), Err(IpRefusal::NoBase { base_idx: 0 }));
    let far = IpReg { base_idx: 2, offset: 1 };
    assert_eq!(resolve(far, &bases[..2]), Err(IpRefusal::NoBase { base_idx: 2 }));
    assert_eq!(resolve(GRBM_STATUS, &[u32::MAX]), Err(IpRefusal::Overflow { base: u32::MAX, offset: 0x0da4 }));
}
