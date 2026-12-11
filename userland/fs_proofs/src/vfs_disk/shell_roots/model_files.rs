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

//! What the shell asks of the store, answered by the model: the vfs file
//! table for the file in memory, and the owner check of the store and the
//! block layer for the persist.

use super::files::{Files, Read, Size};
use super::model::{path, At, Model, SHELL};
use super::place::DIRS;
use crate::store::OpenMode;
use crate::vfs_disk::blk::store_write::append;

impl Files for Model {
    fn store(&mut self) -> Option<(u32, bool, bool)> {
        Some(self.status)
    }

    fn size(&mut self) -> Size {
        match self.ram.stat(path()) {
            Ok((bytes, false, _, _)) => Size::Is(bytes),
            Ok(_) => Size::Unknown,
            Err(_) => Size::Absent,
        }
    }

    fn read(&mut self, most: usize) -> Read {
        let Ok(fd) = self.ram.open(path(), SHELL, OpenMode::READ) else {
            return Read::Refused;
        };
        let bytes = self.ram.read(fd, SHELL, most);
        let _ = self.ram.close(fd, SHELL);
        bytes.map_or(Read::Refused, Read::Bytes)
    }

    fn keeping(&mut self) -> bool {
        self.keeping
    }

    fn make_dirs(&mut self) {
        if self.runs(At::Dirs) {
            for dir in DIRS {
                let _ = self.ram.mkdir(core::str::from_utf8(dir).expect("text"), SHELL);
            }
        }
    }

    fn unlink(&mut self) {
        if self.runs(At::Unlink) {
            let _ = self.ram.unlink(path());
        }
    }

    fn write(&mut self, bytes: &[u8]) -> bool {
        if !self.runs(At::Write) {
            return false;
        }
        // A write that fails leaves half of the bytes in the file.
        let failed = self.fails(At::Write);
        let part = if failed { &bytes[..bytes.len() / 2] } else { bytes };
        let Ok(fd) = self.ram.open(path(), SHELL, OpenMode::REPLACE) else {
            return false;
        };
        let wrote = self.ram.write(fd, SHELL, part).is_ok();
        self.ram.close(fd, SHELL).is_ok() && wrote && !failed
    }

    fn persist(&mut self) -> bool {
        if !self.runs(At::Persist) || self.fails(At::Persist) {
            return false;
        }
        match self.ram.persistable(path(), SHELL) {
            Ok(data) => append(path(), &data).is_ok(),
            Err(_) => false,
        }
    }
}
