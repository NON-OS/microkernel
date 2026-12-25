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

//! The entries of the root directory that are not files: the allocation
//! bitmap and the up-case table, each with its first cluster and length,
//! the table with the checksum its entry carries, and the volume label.
//! The scan stops at the end-of-directory slot.

use alloc::string::String;
use alloc::vec;

use super::chain::clusters;
use super::volume::ExFat;
use crate::le::{u32_at, u64_at};
use crate::{FsError, Sectors};

const BITMAP: u8 = 0x81;
const UPCASE: u8 = 0x82;
const LABEL: u8 = 0x83;
/// The most a root directory may take, as the writer bounds any directory.
const MOST: usize = 256 << 20;

#[derive(Default)]
pub(super) struct Special {
    /// The first bitmap (the only one on a volume with one table): its
    /// first cluster and length in bytes.
    pub bitmap: Option<(u32, u64)>,
    /// The up-case table: its first cluster, length in bytes and checksum.
    pub upcase: Option<(u32, u64, u32)>,
    /// The volume label, at most 11 UTF-16 units (`crate::label`).
    pub label: Option<String>,
}

pub(super) fn scan<S: Sectors>(v: &mut ExFat<S>) -> Result<Special, FsError> {
    let cl = v.geo.cluster_bytes as usize;
    let root = clusters(v, v.geo.root, MOST / cl, false, false)?;
    let mut found = Special::default();
    for c in root {
        let mut buf = vec![0u8; cl];
        v.bytes(v.cluster_offset(c), &mut buf)?;
        for e in buf.chunks_exact(32) {
            match e[0] {
                0 => return Ok(found),
                BITMAP if e[1] & 1 == 0 => found.bitmap = Some((u32_at(e, 20), u64_at(e, 24))),
                UPCASE => found.upcase = Some((u32_at(e, 20), u64_at(e, 24), u32_at(e, 4))),
                LABEL => {
                    let units = (e[1] as usize).min(11);
                    found.label = crate::label::from_utf16(&e[2..2 + units * 2]);
                }
                _ => {}
            }
        }
    }
    Ok(found)
}
