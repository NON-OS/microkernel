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

//! A mounted NTFS volume: the sector source, the geometry, and the run list
//! of the MFT. A name is matched exactly first, then without regard to case,
//! as Windows looks names up.

use alloc::string::String;
use alloc::vec::Vec;

use super::attr::{attrs, Attr, Body, ATTRIBUTE_LIST, DATA};
use super::boot::{self, Geometry};
use super::index::{names, Entry};
use super::record::{self, IS_DIR};
use super::runs::Run;
use super::{data, record::mft};
use crate::fold::same;
use crate::le::u16_at;
use crate::{read_at, FsError, Sectors};

const ROOT: u64 = 5;
/// The record of $Volume, and the attribute that holds its name.
const VOLUME: u64 = 3;
const VOLUME_NAME: u32 = 0x60;

pub struct Ntfs<S: Sectors> {
    dev: S,
    pub(super) geo: Geometry,
    pub(super) mft: Vec<Run>,
    pub(super) mft_init: u64,
}

impl<S: Sectors> Ntfs<S> {
    pub fn mount(mut dev: S) -> Result<Ntfs<S>, FsError> {
        let geo = boot::read(&mut dev)?;
        let mut v = Ntfs { dev, geo, mft: Vec::new(), mft_init: 0 };
        let (runs, init) = mft(&mut v)?;
        v.mft = runs;
        v.mft_init = init;
        Ok(v)
    }

    pub fn geometry(&self) -> Geometry {
        self.geo
    }

    /// The volume name, the resident $VOLUME_NAME of record 3 ($Volume), or
    /// None.
    pub fn label(&mut self) -> Option<String> {
        let rec = record::read(self, VOLUME).ok()?;
        let list = attrs(&rec).ok()?;
        match list.iter().find(|a| a.kind == VOLUME_NAME)?.body {
            Body::Resident(name) => crate::label::from_utf16(name),
            Body::NonResident { .. } => None,
        }
    }

    pub fn stat(&mut self, path: &str) -> Result<Entry, FsError> {
        let reference = self.resolve(path)?;
        let name = path.rsplit('/').find(|p| !p.is_empty()).unwrap_or("").into();
        self.entry(name, reference)
    }

    pub fn list(&mut self, path: &str) -> Result<Vec<Entry>, FsError> {
        let reference = self.resolve(path)?;
        let rec = record::read(self, reference)?;
        if u16_at(&rec, 22) & IS_DIR == 0 {
            return Err(FsError::NotDir);
        }
        let found = names(self, &rec)?;
        found.into_iter().map(|(n, r)| self.entry(n, r)).collect()
    }

    /// Bytes of the unnamed data stream of the file at `path`; how many.
    pub fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FsError> {
        let reference = self.resolve(path)?;
        let rec = record::read(self, reference)?;
        if u16_at(&rec, 22) & IS_DIR != 0 {
            return Err(FsError::IsDir);
        }
        let list = attrs(&rec)?;
        data::read(self, data_of(&list)?, offset, out)
    }

    fn entry(&mut self, name: String, reference: u64) -> Result<Entry, FsError> {
        let rec = record::read(self, reference)?;
        let dir = u16_at(&rec, 22) & IS_DIR != 0;
        let size = if dir { 0 } else { data_of(&attrs(&rec)?).map(data::size)? };
        Ok(Entry { name, dir, reference, size })
    }

    fn resolve(&mut self, path: &str) -> Result<u64, FsError> {
        let mut at = ROOT;
        for part in path.split('/').filter(|p| !p.is_empty()) {
            let rec = record::read(self, at)?;
            if u16_at(&rec, 22) & IS_DIR == 0 {
                return Err(FsError::NotDir);
            }
            let found = names(self, &rec)?;
            let exact = found.iter().find(|(n, _)| n == part);
            let hit = exact.or_else(|| found.iter().find(|(n, _)| same(n, part)));
            at = hit.ok_or(FsError::NotFound)?.1;
        }
        Ok(at)
    }

    pub(super) fn bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
        read_at(&mut self.dev, offset, out)
    }
}

/// The unnamed data stream; a record whose attributes spill into others
/// through an attribute list is refused, as its stream may lie there.
fn data_of<'a>(list: &'a [Attr<'a>]) -> Result<&'a Attr<'a>, FsError> {
    if list.iter().any(|a| a.kind == ATTRIBUTE_LIST) {
        return Err(FsError::Refused("an NTFS file that needs an attribute list"));
    }
    let d = list.iter().find(|a| a.kind == DATA && a.name.is_empty());
    d.ok_or(FsError::Corrupt("file without data"))
}
