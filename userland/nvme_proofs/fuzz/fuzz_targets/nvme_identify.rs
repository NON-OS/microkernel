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

//! Any bytes as what a controller answers at bring-up: a namespace id, then
//! the fields the driver decides on, written where the Identify Controller
//! and Identify Namespace pages hold them (MDTS, the host memory buffer ask,
//! the size, NLBAF, FLBAS and the LBA formats), then the rest of both pages
//! and the SMART log, each the size the driver reads into, zero-padded.
//! A geometry accepted has a nonzero namespace, a 512- or 4096-byte block
//! and a transfer that fits the 32 KiB data buffer; a host memory buffer
//! offered is never past 128 MiB, never under the minimum asked, and cut into
//! pieces one map and one descriptor page can hold.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvme_proofs::admin::hmb::{plan, MAX_DESCRIPTORS};
use nvme_proofs::admin::{ControllerIdentity, NamespaceIdentity, SmartHealth};
use nvme_proofs::nvm::{NamespaceGeometry, MAX_SECTORS, SECTOR_SIZE};

const PAGE: usize = 4096;
const SMART: usize = 512;
/// The data buffer, MAX_SECTORS of 512 bytes (nvm/constants.rs).
const DATA_BYTES: u64 = MAX_SECTORS as u64 * SECTOR_SIZE as u64;
/// CEILING_PAGES and MAX_CHUNK_PAGES of admin/hmb/plan.rs.
const CEILING_PAGES: u32 = 32_768;
const MAX_CHUNK_PAGES: u32 = 1024;

/// Where the decided fields lie: (controller page?, offset, length).
const FIELDS: [(bool, usize, usize); 6] = [
    (true, 0x4d, 1),
    (true, 0x110, 8),
    (true, 0x14c, 6),
    (false, 0x00, 8),
    (false, 0x19, 2),
    (false, 0x80, 64),
];

fn take<'a>(data: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (head, rest) = data.split_at(n.min(data.len()));
    *data = rest;
    head
}

fn fill(dst: &mut [u8], src: &[u8]) {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
}

fuzz_target!(|data: &[u8]| {
    let mut rest = data;
    let mut nsid = [0u8; 4];
    fill(&mut nsid, take(&mut rest, 4));
    let (mut ctrl, mut ns, mut smart) = ([0u8; PAGE], [0u8; PAGE], [0u8; SMART]);
    for (on_ctrl, at, len) in FIELDS {
        let page = if on_ctrl { &mut ctrl } else { &mut ns };
        fill(&mut page[at..at + len], take(&mut rest, len));
    }
    for page in [&mut ctrl[..], &mut ns[..], &mut smart[..]] {
        let tail = take(&mut rest, page.len());
        let free = page.iter_mut().zip(tail).filter(|(b, _)| **b == 0);
        free.for_each(|(b, &t)| *b = t);
    }
    let nsid = u32::from_le_bytes(nsid);
    let id = ControllerIdentity::parse(&ctrl);
    let ns = NamespaceIdentity::parse(nsid, &ns);
    let _ = SmartHealth::parse(&smart);
    if let Ok(g) = NamespaceGeometry::check(&id, &ns) {
        assert!(g.nsid != 0 && g.capacity_sectors != 0);
        assert!(matches!(g.lba_size, 512 | 4096));
        assert!(g.max_sectors >= 1);
        assert!(u64::from(g.max_sectors) * u64::from(g.lba_size) <= DATA_BYTES);
    }
    if let Some(p) = plan(id.hmb) {
        assert!(p.pages() <= CEILING_PAGES && p.pages() >= id.hmb.minimum);
        assert!(p.piece_pages >= 1 && p.piece_pages <= MAX_CHUNK_PAGES);
        assert!(p.pieces >= 1 && p.pieces <= MAX_DESCRIPTORS);
    }
});
