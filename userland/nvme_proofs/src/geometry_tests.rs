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

//! Whether a namespace gets an I/O queue, and how much one command may move,
//! is decided from the identify pages, which the controller writes. The
//! proofs build those pages byte by byte and run the driver's real parsers
//! and its real decision over them: an absent or empty namespace, a block
//! size the buffers were not built for, a format with metadata or an index
//! the namespace does not have never get a queue, and no MDTS lets a
//! command move more than the data buffer holds.

use crate::admin::{ControllerIdentity, NamespaceIdentity};
use crate::nvm::{NamespaceGeometry, MAX_SECTORS, SECTOR_SIZE};

/// The driver's data buffer: MAX_SECTORS sectors of SECTOR_SIZE bytes.
pub(crate) const DATA_BYTES: u64 = MAX_SECTORS as u64 * SECTOR_SIZE as u64;

/// An identify controller page whose MDTS is `mdts`; the rest is zero.
pub(crate) fn controller_with_mdts(mdts: u8) -> ControllerIdentity {
    let mut page = [0u8; 4096];
    page[0x4d] = mdts;
    ControllerIdentity::parse(&page)
}

/// An identify namespace page: NSZE, NLBAF (zero-based), FLBAS, and the
/// LBA format slots as (metadata bytes, LBADS) pairs.
pub(crate) fn ns_page(nsze: u64, nlbaf: u8, flbas: u8, formats: &[(u16, u8)]) -> [u8; 4096] {
    let mut page = [0u8; 4096];
    page[0x00..0x08].copy_from_slice(&nsze.to_le_bytes());
    page[0x08..0x10].copy_from_slice(&nsze.to_le_bytes());
    page[0x19] = nlbaf;
    page[0x1a] = flbas;
    for (i, &(ms, lbads)) in formats.iter().enumerate() {
        let slot = 0x80 + i * 4;
        page[slot..slot + 2].copy_from_slice(&ms.to_le_bytes());
        page[slot + 2] = lbads;
    }
    page
}

pub(crate) fn accept_page(page: &[u8; 4096]) -> Option<NamespaceGeometry> {
    NamespaceGeometry::check(&controller_with_mdts(0), &NamespaceIdentity::parse(1, page)).ok()
}

#[test]
fn a_namespace_the_controller_did_not_report_gets_no_queue() {
    let id = controller_with_mdts(0);
    // NN = 0: bring-up does not identify a namespace and records it absent.
    assert!(NamespaceGeometry::check(&id, &NamespaceIdentity::absent()).ok().is_none());
    // NSID 0 names no namespace, whatever page comes with it.
    let page = ns_page(1 << 20, 0, 0, &[(0, 9)]);
    assert!(NamespaceGeometry::check(&id, &NamespaceIdentity::parse(0, &page)).ok().is_none());
}

#[test]
fn an_empty_namespace_gets_no_queue() {
    // NSZE = 0 is also what an inactive NSID 1 identifies as.
    for lbads in [9, 12] {
        assert!(accept_page(&ns_page(0, 0, 0, &[(0, lbads)])).is_none(), "LBADS {lbads}");
    }
    assert!(accept_page(&[0u8; 4096]).is_none());
}

#[test]
fn only_the_block_sizes_the_buffers_were_built_for_are_taken() {
    for lbads in 0..=255u8 {
        let g = accept_page(&ns_page(1 << 20, 0, 0, &[(0, lbads)]));
        let expect = matches!(lbads, 9 | 12);
        assert_eq!(g.is_some(), expect, "LBADS {lbads}");
        if let Some(g) = g {
            assert_eq!(g.lba_size, 1 << lbads);
        }
    }
}

#[test]
fn an_accepted_geometry_is_the_page_the_controller_wrote() {
    for (nsze, lbads) in [(1u64, 9u8), (8, 12), (u64::MAX, 9), (0x1_0000_0000, 12)] {
        let page = ns_page(nsze, 0, 0, &[(0, lbads)]);
        let id = controller_with_mdts(0);
        let g = NamespaceGeometry::check(&id, &NamespaceIdentity::parse(7, &page)).ok();
        let g = g.expect("a plain namespace is taken");
        assert_eq!((g.nsid, g.capacity_sectors, g.lba_size), (7, nsze, 1 << lbads));
    }
}
