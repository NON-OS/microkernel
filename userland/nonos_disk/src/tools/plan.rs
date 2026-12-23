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

//! The region an installer writes, decided before its first byte: every
//! bundle the kernel lists, its record rebuilt from the listing and its
//! checked header, and the list that places them, laid out as the image
//! build lays it and held to the rules the kernel will check it by.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{
    lay_out, table_len, BundleError, Name, Record, RegionError, HEADER_LEN, MAX_BUNDLES,
};

use super::error::ToolsError;
use super::source::{Listed, ToolsSource};

/// A bundle as the target holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bundle {
    /// Its index for MkToolchainRead.
    pub index: u64,
    pub record: Record,
    /// Bytes from the start of the partition.
    pub start: u64,
}

/// Seen only by the copy, so the list it writes is the list laid out here.
pub struct ToolsPlan {
    /// Sorted by start, as the list places them.
    pub(super) bundles: Vec<Bundle>,
    /// The list, `LIST_LEN` bytes, written last.
    pub(super) list: Vec<u8>,
    /// Bytes from the start of the partition to the end of the last bundle.
    pub(super) len: u64,
}

impl ToolsPlan {
    /// The region of what `source` lists, for a partition of
    /// `partition_bytes`; `None` when it lists no bundle, so no region is
    /// written and a region already on the target is left to its caller.
    /// Reads only the header of each bundle.
    pub fn read(
        source: &mut dyn ToolsSource,
        partition_bytes: u64,
    ) -> Result<Option<ToolsPlan>, ToolsError> {
        let mut found: Vec<(u64, Record)> = Vec::new();
        for index in 0..=MAX_BUNDLES as u64 {
            let Some(listed) = source.listed(index).map_err(ToolsError::List)? else { break };
            if found.len() >= MAX_BUNDLES {
                return Err(ToolsError::Count);
            }
            found.push((index, record_of(source, index, &listed)?));
        }
        if found.is_empty() {
            return Ok(None);
        }
        let records: Vec<Record> = found.iter().map(|f| f.1).collect();
        let (list, placed, len) = lay_out(&records).map_err(ToolsError::Region)?;
        if len > partition_bytes {
            return Err(ToolsError::TooLarge { needed: len, have: partition_bytes });
        }
        let mut bundles = Vec::with_capacity(placed.len());
        for (slot, p) in (0u32..).zip(placed) {
            let at = found.iter().find(|f| f.1.name == p.record.name);
            let index = at.map(|f| f.0).ok_or(ToolsError::Region(RegionError::Unknown(slot)))?;
            bundles.push(Bundle { index, record: p.record, start: p.start });
        }
        Ok(Some(ToolsPlan { bundles, list, len }))
    }

    pub fn bundles(&self) -> &[Bundle] {
        &self.bundles
    }

    /// Bytes from the start of the partition to the end of the last bundle.
    pub fn region_len(&self) -> u64 {
        self.len
    }
}

/// The record of the bundle at `index`: name, root and body length from
/// the listing, the table length from its header, which the kernel checked
/// against the root before answering, and the header held to the listing.
fn record_of(
    source: &mut dyn ToolsSource,
    index: u64,
    listed: &Listed,
) -> Result<Record, ToolsError> {
    let refuse = |e| ToolsError::Bundle(index, e);
    let name = name_of(&listed.name).map_err(refuse)?;
    let mut header = [0u8; HEADER_LEN];
    source.read(index, 0, &mut header).map_err(|e| ToolsError::Read(index, e))?;
    let table = table_len(&header).map_err(refuse)?;
    if header[24..32] != listed.body_len.to_le_bytes() {
        return Err(refuse(BundleError::BodyLength(listed.body_len)));
    }
    if header[32..64] != listed.name {
        return Err(refuse(BundleError::Name));
    }
    let table_len = u64::try_from(table).map_err(|_| refuse(BundleError::Short))?;
    let record = Record { name, root: listed.root, body_len: listed.body_len, table_len };
    Record::from_bytes(&record.to_bytes()).map_err(refuse)
}

/// The name before the first NUL of a field, refused as the bundle format
/// refuses it. The whole field is held to the checked header after.
fn name_of(field: &[u8; 32]) -> Result<Name, BundleError> {
    let len = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let text = field.get(..len).ok_or(BundleError::Name)?;
    core::str::from_utf8(text).map_err(|_| BundleError::Name).and_then(Name::parse)
}
