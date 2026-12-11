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

//! Open handles on a mounted drive: each names a file and a position and
//! is used only by the process that opened it.

use alloc::vec;
use alloc::vec::Vec;

use crate::entry::Kind;
use crate::reader::{Drive, Sectors, Span};

use super::resolve::resolve;
use super::types::{MountError, Stat, Whence, HANDLES, PER_OWNER};

struct Open {
    owner: u32,
    file: Span,
    pos: u64,
}

pub struct Mount<S: Sectors> {
    pub drive: Drive<S>,
    open: Vec<Option<Open>>,
}

impl<S: Sectors> Mount<S> {
    pub fn new(drive: Drive<S>) -> Self {
        Mount { drive, open: (0..HANDLES).map(|_| None).collect() }
    }

    /// `path` inside the drive ("" is its root), links followed.
    pub fn stat(&self, path: &str) -> Result<Stat, MountError> {
        if path.split('/').all(|p| p.is_empty() || p == ".") {
            return Ok(Stat { size: 0, is_dir: true, mode: 0o555 });
        }
        let real = resolve(&self.drive.table, path).ok_or(MountError::NotFound)?;
        let e = self.drive.table.find(real.as_bytes()).ok_or(MountError::NotFound)?;
        Ok(Stat { size: e.size, is_dir: e.kind == Kind::Dir, mode: e.mode & 0o555 })
    }

    pub fn open(&mut self, path: &str, owner: u32) -> Result<u32, MountError> {
        if self.open.iter().flatten().filter(|o| o.owner == owner).count() >= PER_OWNER {
            return Err(MountError::Full);
        }
        let slot = self.open.iter().position(Option::is_none).ok_or(MountError::Full)?;
        let real = resolve(&self.drive.table, path).ok_or(MountError::NotFound)?;
        let e = self.drive.table.find(real.as_bytes()).ok_or(MountError::NotFound)?;
        if e.kind != Kind::File {
            return Err(MountError::IsDir);
        }
        self.open[slot] = Some(Open { owner, file: Span { offset: e.offset, size: e.size }, pos: 0 });
        Ok(slot as u32)
    }

    fn get(&mut self, h: u32, owner: u32) -> Result<&mut Open, MountError> {
        match self.open.get_mut(h as usize) {
            Some(Some(o)) if o.owner == owner => Ok(o),
            _ => Err(MountError::BadHandle),
        }
    }

    /// Up to `max` bytes from the position of the handle, which moves past them.
    pub fn read(&mut self, h: u32, owner: u32, max: usize) -> Result<Vec<u8>, MountError> {
        let (file, pos) = self.get(h, owner).map(|o| (o.file, o.pos))?;
        let mut out = vec![0u8; core::cmp::min(max as u64, file.size.saturating_sub(pos)) as usize];
        let n = self.drive.read_at(file, pos, &mut out).map_err(MountError::Drive)?;
        out.truncate(n);
        self.get(h, owner)?.pos = pos + n as u64;
        Ok(out)
    }

    pub fn seek(&mut self, h: u32, owner: u32, whence: Whence, off: i64) -> Result<u64, MountError> {
        let o = self.get(h, owner)?;
        let base = match whence {
            Whence::Set => 0,
            Whence::Cur => o.pos as i128,
            Whence::End => o.file.size as i128,
        };
        let to = base + off as i128;
        if !(0..=i128::from(u64::MAX)).contains(&to) {
            return Err(MountError::Invalid);
        }
        o.pos = to as u64;
        Ok(o.pos)
    }

    pub fn close(&mut self, h: u32, owner: u32) -> Result<(), MountError> {
        self.get(h, owner)?;
        self.open[h as usize] = None;
        Ok(())
    }

    /// Closes every handle `owner` holds: the process ended.
    pub fn reap(&mut self, owner: u32) {
        self.close_ended(|o| o != owner);
    }

    /// Closes every handle whose owner `alive` says has ended; how many.
    pub fn close_ended(&mut self, alive: impl Fn(u32) -> bool) -> usize {
        let mut closed = 0;
        for slot in self.open.iter_mut().filter(|o| o.as_ref().is_some_and(|o| !alive(o.owner))) {
            *slot = None;
            closed += 1;
        }
        closed
    }
}
