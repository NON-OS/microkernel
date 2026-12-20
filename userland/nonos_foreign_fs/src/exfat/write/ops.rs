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

//! The three writes a caller asks for, built from the bitmap, directory and
//! entry-set pieces beside this module.

use alloc::vec;

use super::super::volume::ExFat;
use super::alloc_map::{claim, free};
use super::meta::meta;
use super::sets::{build, retarget, retire};
use super::steps::{add, finish, put, release, split};
use crate::{write_at, FsError, SectorsMut};

impl<S: SectorsMut> ExFat<S> {
    /// Writes `data` as the whole of the file at `path`, making or replacing it.
    pub fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), FsError> {
        let m = meta(self)?;
        let (mut d, name) = split(self, path, &m.upcase)?;
        let old = d.find(name, &m.upcase);
        if old.as_ref().is_some_and(|o| o.0.dir) {
            return Err(FsError::IsDir);
        }
        let cl = self.geo.cluster_bytes as usize;
        let run = free(self, &m, data.len().div_ceil(cl))?;
        for (i, &c) in run.iter().enumerate() {
            let mut buf = vec![0u8; cl];
            let part = &data[i * cl..data.len().min((i + 1) * cl)];
            buf[..part.len()].copy_from_slice(part);
            let at = self.cluster_offset(c);
            write_at(self.dev_mut(), at, &buf)?;
        }
        claim(self, &m, &run)?;
        self.dev_mut().flush()?;
        let first = run.first().copied().unwrap_or(0);
        match &old {
            Some((_, i, count)) => {
                let mut set = d.raw[i * 32..(i + count) * 32].to_vec();
                retarget(&mut set, first, data.len() as u64)?;
                put(self, &d, *i, &set)?;
            }
            None => add(
                self,
                &m,
                &mut d,
                &build(name, m.upcase.hash(name), false, first, data.len() as u64),
            )?,
        }
        self.dev_mut().flush()?;
        if let Some((e, _, _)) = old {
            release(self, &m, &e)?;
        }
        finish(self)
    }

    /// Makes the directory `path`.
    pub fn mkdir(&mut self, path: &str) -> Result<(), FsError> {
        let m = meta(self)?;
        let (mut d, name) = split(self, path, &m.upcase)?;
        if d.find(name, &m.upcase).is_some() {
            return Err(FsError::Exists);
        }
        let c = free(self, &m, 1)?[0];
        let cl = self.geo.cluster_bytes as u64;
        let at = self.cluster_offset(c);
        write_at(self.dev_mut(), at, &vec![0u8; cl as usize])?;
        claim(self, &m, &[c])?;
        self.dev_mut().flush()?;
        add(self, &m, &mut d, &build(name, m.upcase.hash(name), true, c, cl))?;
        finish(self)
    }

    /// Removes the file or empty directory at `path`: its set first, then
    /// its clusters.
    pub fn remove(&mut self, path: &str) -> Result<(), FsError> {
        let m = meta(self)?;
        let (d, name) = split(self, path, &m.upcase)?;
        let (e, i, count) = d.find(name, &m.upcase).ok_or(FsError::NotFound)?;
        if e.dir && !self.list(path)?.is_empty() {
            return Err(FsError::NotEmpty);
        }
        let mut set = d.raw[i * 32..(i + count) * 32].to_vec();
        retire(&mut set);
        put(self, &d, i, &set)?;
        self.dev_mut().flush()?;
        release(self, &m, &e)?;
        finish(self)
    }
}
