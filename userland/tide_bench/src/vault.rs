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
//! The vault of the engine on a host: one file per sleeping session in a
//! directory, written whole before the memory of the session is given back.

use std::io::Write;
use std::path::PathBuf;
use tide_engine::engine::Vault;
use tide_engine::tide::IoError;

pub struct Directory {
    pub root: PathBuf,
    /// Bytes the vault holds now.
    pub held: u64,
}

impl Directory {
    pub fn new(root: PathBuf) -> std::io::Result<Directory> {
        std::fs::create_dir_all(&root)?;
        Ok(Directory { root, held: 0 })
    }

    fn path(&self, key: u64) -> PathBuf {
        self.root.join(format!("{key:016x}.kv"))
    }
}

impl Vault for Directory {
    fn put(&mut self, key: u64, bytes: &[u8]) -> Result<(), IoError> {
        let mut f = std::fs::File::create(self.path(key)).map_err(|_| IoError::Device)?;
        f.write_all(bytes).and_then(|()| f.sync_data()).map_err(|_| IoError::Device)?;
        self.held += bytes.len() as u64;
        Ok(())
    }

    fn read(&mut self, key: u64) -> Result<Vec<u8>, IoError> {
        std::fs::read(self.path(key)).map_err(|_| IoError::Range)
    }

    fn remove(&mut self, key: u64) -> Result<(), IoError> {
        let path = self.path(key);
        let len = std::fs::metadata(&path).map_err(|_| IoError::Range)?.len();
        std::fs::remove_file(path).map_err(|_| IoError::Device)?;
        self.held -= len;
        Ok(())
    }
}
