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

//! What the kernel of an installed disk would serve from a tools partition
//! written by an installer: the list parsed against the baked records, and
//! each bundle it places held to its root and every chunk to its hash, as
//! MkToolchainRead checks them (src/fs/toolchains). Refusing the list
//! serves nothing.

use nonos_disk::SECTOR_SIZE;
use nonos_toolchain_bundle::{parse_list, Record, RegionError, LIST_LEN};

use super::mem_disk::MemDisk;

/// The names of the bundles served, or why the list was refused.
pub fn served(
    disk: &MemDisk,
    first: u64,
    sectors: u64,
    records: &[Record],
) -> Result<Vec<String>, RegionError> {
    let list = disk.read_sectors(first, LIST_LEN / SECTOR_SIZE);
    let placed = parse_list(&list, sectors * SECTOR_SIZE as u64, records)?;
    let mut names = Vec::new();
    for p in placed {
        let r = p.record;
        let at = first + p.start / SECTOR_SIZE as u64;
        let hashes_at = r.hashes_at().expect("aligned");
        let n_hashes = (r.chunk_count() * 32) as usize;
        let body = disk.read_sectors(at, (r.body_len as usize).div_ceil(SECTOR_SIZE));
        let hashes =
            disk.read_sectors(at + hashes_at / SECTOR_SIZE as u64, n_hashes.div_ceil(SECTOR_SIZE));
        let hashes = &hashes[..n_hashes];
        let whole = r.check_hashes(hashes).is_ok()
            && (0..r.chunk_count()).all(|i| {
                let span = r.chunk_span(i).expect("a chunk");
                r.check_chunk(hashes, i, &body[span.start as usize..span.end as usize]).is_ok()
            });
        if whole {
            names.push(r.name.as_str().to_string());
        }
    }
    Ok(names)
}
