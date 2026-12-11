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

//! Where everything goes, from the items' sizes alone, before a byte of data
//! is read: each file offset, the regions, and the bytes of the entry table.

use crate::entry::HAS_SHA256;
use crate::layout::*;

use super::item::Item;

pub struct Plan {
    /// Each file offset into the data, in the items' order (None: no data).
    pub offsets: Vec<Option<u64>>,
    pub data_bytes: u64,
    pub table: Vec<u8>,
    pub table_off: u64,
    pub groups_off: u64,
    pub groups: u64,
    pub digests_off: u64,
    pub data_off: u64,
}

/// `items` sorted by path, bytewise, as the table must be. Every file starts
/// on an ALIGN boundary of the data, so a direct read of one starts whole.
pub fn plan(items: &[(Vec<u8>, Item)]) -> Plan {
    let mut at = 0u64;
    let mut data_bytes = 0u64;
    let offsets: Vec<Option<u64>> = items
        .iter()
        .map(|(_, item)| match item {
            Item::File { source, .. } => {
                let off = at;
                data_bytes = off + source.size();
                at = round_up(data_bytes, ALIGN).unwrap_or(u64::MAX);
                Some(off)
            }
            _ => None,
        })
        .collect();
    let table = table(items, &offsets);
    let chunks = chunks(data_bytes);
    let groups = groups(chunks);
    let table_off = HEADER_BYTES as u64;
    let groups_off = round_up(table_off + table.len() as u64, ALIGN).unwrap_or(u64::MAX);
    let digests_off = round_up(groups_off + groups * DIGEST_BYTES as u64, ALIGN).unwrap_or(u64::MAX);
    let data_off = round_up(digests_off + chunks * DIGEST_BYTES as u64, ALIGN).unwrap_or(u64::MAX);
    Plan { offsets, data_bytes, table, table_off, groups_off, groups, digests_off, data_off }
}

fn table(items: &[(Vec<u8>, Item)], offsets: &[Option<u64>]) -> Vec<u8> {
    let mut records = Vec::with_capacity(items.len() * RECORD_BYTES);
    let mut pool = Vec::new();
    let put = |pool: &mut Vec<u8>, s: &[u8]| {
        let off = pool.len() as u32;
        pool.extend_from_slice(s);
        (off, s.len() as u32)
    };
    for ((path, item), off) in items.iter().zip(offsets) {
        let (p_off, p_len) = put(&mut pool, path);
        let (kind, mode, link, size, sha) = match item {
            Item::File { source, mode, sha256 } => (1u8, *mode, &[][..], source.size(), *sha256),
            Item::Dir { mode } => (2, *mode, &[][..], 0, None),
            Item::Link { target } => (3, 0o777, &target[..], 0, None),
        };
        let (l_off, l_len) = if link.is_empty() { (0, 0) } else { put(&mut pool, link) };
        let mut r = [0u8; RECORD_BYTES];
        r[0..4].copy_from_slice(&p_off.to_le_bytes());
        r[4..8].copy_from_slice(&p_len.to_le_bytes());
        r[8..12].copy_from_slice(&l_off.to_le_bytes());
        r[12..16].copy_from_slice(&l_len.to_le_bytes());
        r[16] = kind;
        r[17] = if sha.is_some() { HAS_SHA256 } else { 0 };
        r[18..20].copy_from_slice(&mode.to_le_bytes());
        r[24..32].copy_from_slice(&off.unwrap_or(0).to_le_bytes());
        r[32..40].copy_from_slice(&size.to_le_bytes());
        r[40..72].copy_from_slice(&sha.unwrap_or([0; 32]));
        records.extend_from_slice(&r);
    }
    let mut out = Vec::with_capacity(TABLE_HEAD_BYTES + records.len() + pool.len());
    out.extend_from_slice(&(items.len() as u32).to_le_bytes());
    out.extend_from_slice(&((TABLE_HEAD_BYTES + records.len()) as u32).to_le_bytes());
    out.extend_from_slice(&records);
    out.extend_from_slice(&pool);
    out
}
