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

//! The limits of the LBA map: a plan never overflows and refuses LBA sizes it
//! cannot map, chunks cover the body under the ceiling the capsule shares, and
//! capacity is reported in 512-byte sectors.

use crate::admin::{ControllerIdentity, NamespaceIdentity};
use crate::lba_map::{
    addressable, capacity_sectors, chunks, lbas_per_request, max_transfer_bytes, plan,
};
use crate::lba_map_tests::BUFFER;
use crate::nvm::{max_transfer_bytes as capsule_max_transfer_bytes, NamespaceGeometry};

#[test]
fn a_plan_never_overflows_and_refuses_lba_sizes_it_cannot_map() {
    assert!(plan(u64::MAX, 512, 4096).is_none());
    assert!(plan(u64::MAX / 512, 1024, 4096).is_none());
    assert!(plan(u64::MAX / 512, 0, 4096).is_some());
    for bad in [0u32, 256, 511, 520, 3072, 4097] {
        assert!(plan(0, 512, bad).is_none(), "{bad}");
        assert!(!addressable(bad, BUFFER as u32), "{bad}");
    }
    for good in [512u32, 1024, 2048, 4096, 8192, 16384, 32768] {
        assert!(addressable(good, BUFFER as u32), "{good}");
    }
    assert!(!addressable(65536, BUFFER as u32), "one LBA past the buffer");
}

#[test]
fn chunks_cover_the_body_and_never_exceed_the_ceiling() {
    for lba_size in [512u32, 4096] {
        for per in 1..=70u64 {
            for lbas in 1..=150u64 {
                let w = crate::lba_map::Whole { lba: 1000, lbas, at: 7 };
                let mut next_lba = 1000;
                let mut next_off = 0usize;
                for (lba, n, off) in chunks(w, per, lba_size) {
                    assert!(n >= 1 && n <= per);
                    assert_eq!(lba, next_lba);
                    assert_eq!(off, next_off);
                    next_lba += n;
                    next_off += n as usize * lba_size as usize;
                }
                assert_eq!(next_lba, 1000 + lbas);
            }
        }
    }
}

#[test]
fn the_client_ceiling_is_the_capsules() {
    for mdts in 0..=255u8 {
        assert_eq!(max_transfer_bytes(mdts, BUFFER), capsule_max_transfer_bytes(mdts), "{mdts}");
        for lbads in [9u8, 12] {
            let mut ns = [0u8; 4096];
            ns[0..8].copy_from_slice(&(1u64 << 30).to_le_bytes());
            ns[0x82] = lbads;
            let mut ctrl = [0u8; 4096];
            ctrl[0x4d] = mdts;
            let g = NamespaceGeometry::check(
                &ControllerIdentity::parse(&ctrl),
                &NamespaceIdentity::parse(1, &ns),
            )
            .expect("a plain namespace is served");
            let per = lbas_per_request(mdts, 1 << lbads, BUFFER);
            assert_eq!(per, g.max_sectors as u64, "MDTS {mdts}, LBADS {lbads}");
            assert!(per >= 1);
        }
    }
}

#[test]
fn capacity_is_reported_in_512_byte_sectors() {
    assert_eq!(capacity_sectors(1000, 512), Some(1000));
    assert_eq!(capacity_sectors(1000, 4096), Some(8000));
    // A 1 TB drive at 4 KiB LBAs.
    assert_eq!(capacity_sectors(244_190_646, 4096), Some(1_953_525_168));
    assert_eq!(capacity_sectors(u64::MAX / 4, 4096), None);
}
