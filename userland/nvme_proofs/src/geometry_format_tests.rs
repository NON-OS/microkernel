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

//! The LBA format a namespace selects: one carrying metadata, or an index past
//! NLBAF or past the sixteen slots, gets no queue.

use crate::admin::NamespaceIdentity;
use crate::geometry_tests::{accept_page, ns_page};

#[test]
fn a_format_carrying_metadata_is_refused() {
    for lbads in [9u8, 12] {
        for ms in [1u16, 8, 16, 64, 0x8000, 0xffff] {
            // FLBAS bit 4 set puts the metadata inside each block, clear in a
            // separate buffer; the driver provides for neither.
            for flbas in [0x00u8, 0x10] {
                let g = accept_page(&ns_page(1 << 20, 0, flbas, &[(ms, lbads)]));
                assert!(g.is_none(), "LBADS {lbads} with {ms} metadata bytes, FLBAS {flbas:#x}");
            }
        }
        assert!(accept_page(&ns_page(1 << 20, 0, 0x10, &[(0, lbads)])).is_some());
    }
}

#[test]
fn a_format_index_past_nlbaf_is_refused() {
    // Every slot holds a usable 512-byte format, so only the index decides.
    let formats = [(0u16, 9u8); 16];
    for nlbaf in 0..16u8 {
        for index in 0..16u8 {
            let g = accept_page(&ns_page(1 << 20, nlbaf, index, &formats));
            assert_eq!(g.is_some(), index <= nlbaf, "FLBAS {index} with NLBAF {nlbaf}");
        }
    }
}

#[test]
fn an_index_reaching_past_the_sixteen_slots_is_refused() {
    let formats = [(0u16, 12u8); 16];
    for upper in 1..4u8 {
        for index in 0..16u8 {
            let flbas = (upper << 5) | index;
            let page = ns_page(1 << 20, 63, flbas, &formats);
            assert_eq!(NamespaceIdentity::parse(1, &page).format_index_upper, upper);
            assert!(accept_page(&page).is_none(), "FLBAS {flbas:#x}");
        }
    }
}
