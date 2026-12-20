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

//! The three writes a caller asks for, built from the table, slot and name
//! pieces beside this module.

use alloc::vec;

use super::super::boot::Width;
use super::super::volume::Fat;
use super::layout::{forget_hints, layout};
use super::names::short_entry;
use super::slots::slots;
use super::steps::{add, free_chain, retarget, split};
use super::table;
use crate::{write_at, FsError, SectorsMut};

impl<S: SectorsMut> Fat<S> {
    /// Writes `data` as the whole of the file at `path`, making it when it
    /// is not there and replacing it when it is.
    pub fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), FsError> {
        let lay = layout(self)?;
        let (parent, name) = split(self, path)?;
        let size = u32::try_from(data.len()).map_err(|_| FsError::NoSpace)?;
        let mut s = slots(self, parent.first)?;
        let wide = self.geo.width == Width::Fat32;
        let old = s.find(name, wide);
        if old.as_ref().is_some_and(|o| o.0.dir) {
            return Err(FsError::IsDir);
        }
        let cl = self.geo.cluster_bytes as usize;
        let clusters = table::free(self, data.len().div_ceil(cl))?;
        for (i, &c) in clusters.iter().enumerate() {
            let mut buf = vec![0u8; cl];
            let part = &data[i * cl..data.len().min((i + 1) * cl)];
            buf[..part.len()].copy_from_slice(part);
            let at = self.cluster_offset(c);
            write_at(self.parts().0, at, &buf)?;
        }
        table::chain(self, &lay, &clusters)?;
        let first = clusters.first().copied().unwrap_or(0);
        self.parts().0.flush()?;
        match &old {
            Some((_, slot, _)) => {
                let entry = retarget(&s.raw[slot * 32..slot * 32 + 32], first, size)?;
                write_at(self.parts().0, s.at[*slot], &entry)?;
            }
            None => add(self, &lay, &mut s, name, false, first, size)?,
        }
        self.parts().0.flush()?;
        if let Some((e, _, _)) = old {
            free_chain(self, &lay, e.first)?;
        }
        forget_hints(self, &lay)?;
        self.parts().0.flush()
    }

    /// Makes the directory `path`, with its `.` and `..` entries.
    pub fn mkdir(&mut self, path: &str) -> Result<(), FsError> {
        let lay = layout(self)?;
        let (parent, name) = split(self, path)?;
        let mut s = slots(self, parent.first)?;
        if s.find(name, self.geo.width == Width::Fat32).is_some() {
            return Err(FsError::Exists);
        }
        let c = table::free(self, 1)?[0];
        let mut buf = vec![0u8; self.geo.cluster_bytes as usize];
        buf[..32].copy_from_slice(&short_entry(b".          ", true, c, 0));
        buf[32..64].copy_from_slice(&short_entry(b"..         ", true, parent.first, 0));
        let at = self.cluster_offset(c);
        write_at(self.parts().0, at, &buf)?;
        table::set(self, &lay, c, table::end(self.geo.width))?;
        self.parts().0.flush()?;
        add(self, &lay, &mut s, name, true, c, 0)?;
        forget_hints(self, &lay)?;
        self.parts().0.flush()
    }

    /// Removes the file or empty directory at `path`: its entry first, then
    /// its clusters, so a cut leaves at worst clusters no entry names.
    pub fn remove(&mut self, path: &str) -> Result<(), FsError> {
        let lay = layout(self)?;
        let (parent, name) = split(self, path)?;
        let s = slots(self, parent.first)?;
        let (e, short, first) =
            s.find(name, self.geo.width == Width::Fat32).ok_or(FsError::NotFound)?;
        if e.dir && !super::super::dir::entries(self, e.first)?.is_empty() {
            return Err(FsError::NotEmpty);
        }
        for i in first..=short {
            write_at(self.parts().0, s.at[i], &[0xE5])?;
        }
        self.parts().0.flush()?;
        free_chain(self, &lay, e.first)?;
        forget_hints(self, &lay)?;
        self.parts().0.flush()
    }
}
