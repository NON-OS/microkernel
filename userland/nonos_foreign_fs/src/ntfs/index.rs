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

//! The `$I30` index of a directory: the entries in its root, and the index
//! records of its allocation reached through each entry that points below.
//! Each index record is read once at most, and as many as the allocation
//! can hold, so a damaged tree that points back on itself ends. DOS short
//! names and the system files below record 16 are not listed.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::attr::{attrs, named, Body, INDEX_ALLOCATION, INDEX_ROOT};
use super::data::{read_runs, runs_of, size};
use super::fixup::apply;
use super::volume::Ntfs;
use crate::le::{u16_at, u32_at, u64_at};
use crate::{FsError, Sectors};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    /// The file reference: record number and sequence.
    pub reference: u64,
    pub size: u64,
}

const SUB_NODE: u16 = 1;
const LAST: u16 = 2;
const DOS: u8 = 2;
const FIRST_USER: u64 = 16;

/// The (name, reference) pairs of an index node, and the VCNs below it.
fn node(b: &[u8], out: &mut Vec<(String, u64)>, below: &mut Vec<u64>) -> Result<(), FsError> {
    let bad = || FsError::Corrupt("index entry");
    let (start, end) = (u32_at(b, 0) as usize, (u32_at(b, 4) as usize).min(b.len()));
    let mut at = start;
    while at + 16 <= end {
        let e = &b[at..];
        let (len, key, flags) = (u16_at(e, 8) as usize, u16_at(e, 10) as usize, u16_at(e, 12));
        if len < 16 || len % 8 != 0 || at + len > end || 16 + key > len {
            return Err(bad());
        }
        if flags & SUB_NODE != 0 {
            below.push(u64_at(e, len - 8));
        }
        if flags & LAST != 0 {
            return Ok(());
        }
        let k = &e[16..16 + key];
        let units = *k.get(64).ok_or_else(bad)? as usize;
        let name = k.get(66..66 + 2 * units).ok_or_else(bad)?;
        let reference = u64_at(e, 0);
        if k[65] != DOS && reference & 0xFFFF_FFFF_FFFF >= FIRST_USER {
            let utf16 = name.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]));
            let s: String = char::decode_utf16(utf16).map(|c| c.unwrap_or('\u{FFFD}')).collect();
            out.push((s, reference));
        }
        at += len;
    }
    Err(FsError::Corrupt("index node without its last entry"))
}

pub(super) fn names<S: Sectors>(
    v: &mut Ntfs<S>,
    rec: &[u8],
) -> Result<Vec<(String, u64)>, FsError> {
    let list = attrs(rec)?;
    let root = list.iter().find(|a| a.kind == INDEX_ROOT && named(a, "$I30"));
    let root = match root.map(|a| a.body) {
        Some(Body::Resident(b)) if b.len() >= 32 => b,
        _ => return Err(FsError::Corrupt("directory without its index root")),
    };
    let (mut out, mut below) = (Vec::new(), Vec::new());
    node(&root[16..], &mut out, &mut below)?;
    if below.is_empty() {
        return Ok(out);
    }
    let alloc = list.iter().find(|a| a.kind == INDEX_ALLOCATION && named(a, "$I30"));
    let alloc = alloc.ok_or(FsError::Corrupt("index without its allocation"))?;
    let (runs, total) = (runs_of(v, alloc)?, size(alloc));
    let ib = v.geo.index_bytes as u64;
    // A VCN counts clusters, or 512-byte blocks when a record is smaller.
    let unit = if ib >= v.geo.cluster_bytes as u64 { v.geo.cluster_bytes as u64 } else { 512 };
    let mut seen = BTreeSet::new();
    while let Some(vcn) = below.pop() {
        let at = vcn.checked_mul(unit).filter(|&a| a + ib <= total);
        let at = at.ok_or(FsError::Corrupt("index record outside its allocation"))?;
        if !seen.insert(vcn) {
            return Err(FsError::Corrupt("index points back on itself"));
        }
        let mut r = vec![0u8; ib as usize];
        read_runs(v, &runs, total, at, &mut r)?;
        apply(&mut r, b"INDX")?;
        node(&r[24..], &mut out, &mut below)?;
    }
    Ok(out)
}
