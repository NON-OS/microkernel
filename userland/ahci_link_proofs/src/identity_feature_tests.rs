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

//! The 48-bit Address feature words of an IDENTIFY DEVICE block: counted
//! only under their validity bits, never replaced by words 60-61, and every
//! request on the largest disk served names an LBA the FIS carries.

use crate::constants::identify::IDENTIFY_WORDS;
use crate::identity::{capacity, Refusal};
use crate::identity_tests::{qemu_block, rw_body, set_lba28, LBA48_LIMIT};
use crate::protocol::E_NXIO;
use crate::rw_parse::parse;

#[test]
fn a_48_bit_count_without_both_feature_bits_is_refused() {
    let mut supported_only = qemu_block(1000);
    supported_only[86] &= !(1 << 10);
    assert_eq!(capacity(&supported_only), Err(Refusal::No48BitAddress), "supported, not enabled");

    let mut enabled_only = qemu_block(1000);
    enabled_only[83] &= !(1 << 10);
    assert_eq!(capacity(&enabled_only), Err(Refusal::No48BitAddress), "enabled, not supported");
}

#[test]
fn feature_words_count_only_under_their_validity_bits() {
    for top in [0x0000u16, 0x8000, 0xc000] {
        let mut w = qemu_block(1000);
        w[83] = (w[83] & !0xc000) | top;
        assert_eq!(capacity(&w), Err(Refusal::No48BitAddress), "word 83 bits 15:14 = {top:#x}");

        let mut w = qemu_block(1000);
        w[87] = (w[87] & !0xc000) | top;
        assert_eq!(capacity(&w), Err(Refusal::No48BitAddress), "word 87 bits 15:14 = {top:#x}");
    }
}

#[test]
fn an_all_zero_or_all_ones_block_is_refused() {
    assert_eq!(capacity(&[0u16; IDENTIFY_WORDS]), Err(Refusal::No48BitAddress));
    assert_eq!(capacity(&[0xffffu16; IDENTIFY_WORDS]), Err(Refusal::No48BitAddress));
}

#[test]
fn words_60_61_never_change_what_a_48_bit_disk_serves() {
    for lba28 in [0u32, 1, 999, 1001, 0x0FFF_FFFF, 0x1000_0000, u32::MAX] {
        let mut w = qemu_block(1000);
        set_lba28(&mut w, lba28);
        assert_eq!(capacity(&w), Ok(1000), "words 60-61 = {lba28:#x}");
    }
}

#[test]
fn every_request_on_the_largest_served_disk_names_an_lba_a_fis_carries() {
    let served = capacity(&qemu_block(LBA48_LIMIT - 1)).expect("largest 48-bit disk is served");
    assert_eq!(parse(&rw_body(served - 1, 1), served), Ok((served - 1, 1)), "the last sector");
    assert_eq!(parse(&rw_body(served, 1), served), Err(E_NXIO), "the first LBA past 48 bits");
    assert_eq!(parse(&rw_body(LBA48_LIMIT + 5, 1), served), Err(E_NXIO), "an LBA a FIS would wrap");
}
