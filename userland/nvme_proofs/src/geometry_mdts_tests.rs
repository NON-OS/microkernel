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

//! How much one command may move under MDTS: never past the data buffer the
//! driver owns, and less under a small MDTS, held to the spec worked out apart
//! from the driver.

use crate::admin::NamespaceIdentity;
use crate::geometry_tests::{controller_with_mdts, ns_page, DATA_BYTES};
use crate::nvm::{NamespaceGeometry, MAX_SECTORS};
use crate::server::handlers::parse_rw_within;

/// What the spec lets one command move under this MDTS (4 KiB pages), or
/// None for no limit, worked out apart from the driver.
fn spec_mdts_bytes(mdts: u8) -> Option<u128> {
    if mdts == 0 {
        None
    } else {
        Some(4096u128 << mdts.min(100))
    }
}

#[test]
fn no_mdts_takes_a_command_past_the_data_buffer() {
    for mdts in 0..=255u8 {
        for lbads in [9u8, 12] {
            let page = ns_page(1 << 30, 0, 0, &[(0, lbads)]);
            let ns = NamespaceIdentity::parse(1, &page);
            let g = NamespaceGeometry::check(&controller_with_mdts(mdts), &ns)
                .expect("MDTS alone never refuses a namespace");
            let lba = 1u64 << lbads;
            let bytes = g.max_sectors as u64 * lba;
            assert!(g.max_sectors >= 1, "MDTS {mdts}");
            assert!(bytes <= DATA_BYTES, "MDTS {mdts} lets {bytes} bytes through");
            let allowed =
                spec_mdts_bytes(mdts).map_or(DATA_BYTES, |m| m.min(DATA_BYTES as u128) as u64);
            assert_eq!(g.max_sectors as u64, allowed / lba, "MDTS {mdts}, LBADS {lbads}");
            // The server bounds every request by this ceiling.
            for n in [1, g.max_sectors, g.max_sectors + 1, MAX_SECTORS, u32::MAX] {
                let mut body = [0u8; 12];
                body[8..12].copy_from_slice(&n.to_le_bytes());
                if let Ok((_, taken)) = parse_rw_within(&body, 1 << 30, g.max_sectors) {
                    assert!(taken as u64 * lba <= DATA_BYTES.min(allowed));
                }
            }
        }
    }
}

#[test]
fn a_small_mdts_shrinks_each_command() {
    // (MDTS, sectors per command at 512-byte LBAs, at 4096-byte LBAs)
    for (mdts, at_512, at_4096) in
        [(0u8, 64u32, 8u32), (1, 16, 2), (2, 32, 4), (3, 64, 8), (255, 64, 8)]
    {
        for (lbads, want) in [(9u8, at_512), (12, at_4096)] {
            let page = ns_page(1 << 30, 0, 0, &[(0, lbads)]);
            let ns = NamespaceIdentity::parse(1, &page);
            let g = NamespaceGeometry::check(&controller_with_mdts(mdts), &ns).ok();
            assert_eq!(g.map(|g| g.max_sectors), Some(want), "MDTS {mdts}, LBADS {lbads}");
        }
    }
}
