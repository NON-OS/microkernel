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

//! Identify pages a controller wrote at random, the bytes the decision reads
//! pulled toward their edges: the geometry the driver takes is exactly what
//! the spec allows, and the named edges pin each rule one by one.

use crate::admin::ControllerIdentity;
use crate::geometry_tests::{controller_with_mdts, ns_page, DATA_BYTES};
use crate::hostile_rig::{identify, spec_geometry, Rng, ROUNDS};
use crate::nvm::NamespaceGeometry;

#[test]
fn a_hostile_identify_page_gives_only_the_geometry_the_spec_allows() {
    let mut r = Rng(0x1d3e_47f1_beef_cafe);
    let mut taken = 0u64;
    for round in 0..ROUNDS {
        // Identify pages: the bytes the decision reads, drawn at random and
        // pulled toward the edges; every 64th page is random throughout.
        let mdts = if r.chance(4) { r.below(4) as u8 } else { r.next() as u8 };
        let nn = if r.chance(8) { 0 } else { r.next() as u32 | 1 };
        let nsze = if r.chance(8) { 0 } else { r.next() };
        let formats: Vec<(u16, u8)> = (0..16)
            .map(|_| {
                let ms = if r.chance(4) { r.next() as u16 } else { 0 };
                let lbads = if r.chance(4) { r.next() as u8 } else { [9, 12][r.below(2) as usize] };
                (ms, lbads)
            })
            .collect();
        let nlbaf = if r.chance(2) { r.below(16) as u8 } else { r.next() as u8 };
        let flbas = if r.chance(4) { r.next() as u8 } else { r.below(16) as u8 };
        let mut page = ns_page(nsze, nlbaf, flbas, &formats);
        if round % 64 == 1 {
            for b in page.iter_mut() {
                *b = r.next() as u8;
            }
        }
        let ns = identify(nn, &page);
        assert!(ns.format_index < 16, "a format slot past the sixteen parsed");
        let mut id_page = [0u8; 4096];
        id_page[0x4d] = mdts;
        id_page[0x204..0x208].copy_from_slice(&nn.to_le_bytes());
        let id = ControllerIdentity::parse(&id_page);
        let got = NamespaceGeometry::check(&id, &ns).ok().map(|g| {
            assert!(g.max_sectors >= 1);
            assert!(g.max_sectors as u64 * g.lba_size as u64 <= DATA_BYTES);
            (g.capacity_sectors, g.lba_size, g.max_sectors)
        });
        assert_eq!(got, spec_geometry(mdts, nn, &page), "round {round}");
        taken += got.is_some() as u64;
    }
    assert!(taken > ROUNDS / 100, "a namespace taken only {taken} times");
}

#[test]
fn named_identify_boundaries() {
    // (what, MDTS, NN, NSZE, NLBAF, FLBAS, (metadata, LBADS) at the
    //  selected slot, sectors per command or None for no I/O queue)
    type Case = (&'static str, u8, u32, u64, u8, u8, (u16, u8), Option<u32>);
    let cases: [Case; 16] = [
        ("MDTS 0 (no limit), 512-byte LBAs", 0, 1, 1 << 20, 0, 0, (0, 9), Some(64)),
        ("MDTS 0 (no limit), 4096-byte LBAs", 0, 1, 1 << 20, 0, 0, (0, 12), Some(8)),
        ("MDTS 1 (8 KiB)", 1, 1, 1 << 20, 0, 0, (0, 9), Some(16)),
        ("MDTS 255", 255, 1, 1 << 20, 0, 0, (0, 12), Some(8)),
        ("NN 0", 0, 0, 1 << 20, 0, 0, (0, 9), None),
        ("NSZE 0", 0, 1, 0, 0, 0, (0, 9), None),
        ("NSZE all ones", 0, 1, u64::MAX, 0, 0, (0, 9), Some(64)),
        ("LBADS 8", 0, 1, 1 << 20, 0, 0, (0, 8), None),
        ("LBADS 13", 0, 1, 1 << 20, 0, 0, (0, 13), None),
        ("LBADS 32", 0, 1, 1 << 20, 0, 0, (0, 32), None),
        ("LBADS 255", 0, 1, 1 << 20, 0, 0, (0, 255), None),
        ("8 bytes of metadata inside each block", 0, 1, 1 << 20, 0, 0x10, (8, 9), None),
        ("8 bytes of metadata in a separate buffer", 0, 1, 1 << 20, 0, 0, (8, 9), None),
        ("FLBAS 1 with NLBAF 0", 0, 1, 1 << 20, 0, 1, (0, 9), None),
        ("FLBAS 15 with NLBAF 15", 0, 1, 1 << 20, 15, 15, (0, 9), Some(64)),
        ("FLBAS index bits 6:5 set", 0, 1, 1 << 20, 63, 0x20, (0, 9), None),
    ];
    for (what, mdts, nn, nsze, nlbaf, flbas, format, expect) in cases {
        let mut formats = [(0xffffu16, 255u8); 16];
        formats[(flbas & 0x0f) as usize] = format;
        let page = ns_page(nsze, nlbaf, flbas, &formats);
        let g = NamespaceGeometry::check(&controller_with_mdts(mdts), &identify(nn, &page)).ok();
        assert_eq!(g.as_ref().map(|g| g.max_sectors), expect, "{what}");
        if let Some(g) = g {
            assert_eq!(g.capacity_sectors, nsze, "{what}");
        }
    }
}
