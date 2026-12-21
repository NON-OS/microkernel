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

//! The subnet mask option (RFC 2132 section 3.3) as net.dhcp turns it into
//! a prefix: a mask is ones then zeros (RFC 950), and any other is refused.

use super::mask::mask_to_prefix;

#[test]
fn every_contiguous_mask_gives_its_length() {
    for prefix in 1..=32u32 {
        let mask = (u32::MAX << (32 - prefix)).to_be_bytes();
        assert_eq!(mask_to_prefix(&mask), Some(prefix as u8), "/{prefix}");
    }
}

#[test]
fn the_common_masks_read_as_written() {
    assert_eq!(mask_to_prefix(&[255, 255, 255, 0]), Some(24));
    assert_eq!(mask_to_prefix(&[255, 255, 0, 0]), Some(16));
    assert_eq!(mask_to_prefix(&[255, 255, 255, 252]), Some(30));
    assert_eq!(mask_to_prefix(&[255, 255, 255, 255]), Some(32));
}

#[test]
fn a_zero_mask_is_refused() {
    assert_eq!(mask_to_prefix(&[0; 4]), None);
}

#[test]
fn a_mask_with_a_gap_is_refused() {
    for mask in [[255, 0, 255, 0], [255, 255, 255, 1], [0, 255, 255, 255], [255, 254, 255, 0]] {
        assert_eq!(mask_to_prefix(&mask), None, "{mask:?}");
    }
}

// Read in the wrong byte order, a /24 mask has its ones at the low end.
#[test]
fn the_mask_is_read_in_network_order() {
    assert_eq!(mask_to_prefix(&[0, 255, 255, 255]), None);
    assert_eq!(mask_to_prefix(&[128, 0, 0, 0]), Some(1));
}

#[test]
fn every_one_bit_gap_is_refused() {
    for prefix in 2..=32u32 {
        let full = u32::MAX << (32 - prefix);
        for hole in (32 - prefix + 1)..32 {
            let mask = (full & !(1 << hole)).to_be_bytes();
            assert_eq!(mask_to_prefix(&mask), None, "/{prefix} without bit {hole}");
        }
    }
}
