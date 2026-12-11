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
//! The capability list as an owned array: in bit order, one bit each, and
//! every bit maps to its capability and back, as the slice literal did.

use super::{bits_to_caps, caps_to_bits, Capability};

#[test]
fn the_array_is_the_list_in_bit_order_one_bit_each() {
    assert_eq!(Capability::ALL.len(), Capability::COUNT);
    assert_eq!(Capability::all(), &Capability::ALL[..]);
    assert_eq!(Capability::count(), Capability::COUNT);
    let mut i = 0;
    while i < Capability::COUNT {
        let c = Capability::ALL[i];
        assert!(c.bit().is_power_of_two(), "{c:?}");
        assert_eq!(Capability::from_bit(c.bit()), Some(c));
        if i > 0 {
            assert!(Capability::ALL[i - 1].bit() < c.bit(), "bit order at {c:?}");
        }
        i += 1;
    }
}

#[test]
fn every_bit_maps_both_ways() {
    let mut seen = 0;
    for b in 0..64 {
        match Capability::from_bit(1u64 << b) {
            Some(c) => {
                seen += 1;
                assert!(Capability::ALL.contains(&c), "bit {b}");
                assert_eq!(bits_to_caps(1u64 << b), [c]);
            }
            None => assert!(bits_to_caps(1u64 << b).is_empty(), "bit {b}"),
        }
    }
    assert_eq!(seen, Capability::COUNT);
    let every = caps_to_bits(&Capability::ALL);
    assert_eq!(bits_to_caps(every), Capability::ALL.to_vec());
    assert_eq!(Capability::from_bit(0), None);
}
