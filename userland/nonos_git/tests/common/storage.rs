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

//! A `Storage` over a real directory, so tests use the same public API a
//! capsule does, over a filesystem git can also read.

use std::fs;
use std::path::PathBuf;

use nonos_git::{Storage, StorageError};

pub struct DirStorage {
    root: PathBuf,
    /// Every byte handed out by `read` and `read_at`, so a test can measure
    /// what an operation reads.
    reads: std::cell::Cell<u64>,
}

impl DirStorage {
    pub fn new(root: PathBuf) -> DirStorage {
        DirStorage { root, reads: std::cell::Cell::new(0) }
    }

    /// Bytes read so far.
    #[allow(dead_code)]
    pub fn bytes_read(&self) -> u64 {
        self.reads.get()
    }
}

impl Storage for DirStorage {
    fn read(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        let out = fs::read(self.root.join(path)).map_err(map_err)?;
        self.reads.set(self.reads.get() + out.len() as u64);
        Ok(out)
    }

    fn read_at(&self, path: &str, offset: u64, len: usize) -> Result<Vec<u8>, StorageError> {
        use std::io::{Read, Seek, SeekFrom};
        let mut file = fs::File::open(self.root.join(path)).map_err(map_err)?;
        file.seek(SeekFrom::Start(offset)).map_err(map_err)?;
        let mut out = Vec::new();
        file.take(len as u64).read_to_end(&mut out).map_err(map_err)?;
        self.reads.set(self.reads.get() + out.len() as u64);
        Ok(out)
    }

    fn write(&mut self, path: &str, data: &[u8]) -> Result<(), StorageError> {
        let full = self.root.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|_| StorageError::Io)?;
        }
        fs::write(full, data).map_err(|_| StorageError::Io)
    }

    fn exists(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    fn create_dir_all(&mut self, path: &str) -> Result<(), StorageError> {
        fs::create_dir_all(self.root.join(path)).map_err(|_| StorageError::Io)
    }

    fn read_dir(&self, path: &str) -> Result<Vec<String>, StorageError> {
        let mut out = Vec::new();
        for entry in fs::read_dir(self.root.join(path)).map_err(map_err)? {
            let name = entry.map_err(|_| StorageError::Io)?.file_name();
            out.push(name.to_string_lossy().into_owned());
        }
        Ok(out)
    }

    fn is_dir(&self, path: &str) -> bool {
        self.root.join(path).is_dir()
    }

    fn remove_file(&mut self, path: &str) -> Result<(), StorageError> {
        let full = self.root.join(path);
        if full.is_dir() {
            return Err(StorageError::Io);
        }
        fs::remove_file(full).map_err(map_err)
    }

    fn remove_dir(&mut self, path: &str) -> Result<(), StorageError> {
        let full = self.root.join(path);
        if !full.exists() {
            return Err(StorageError::NotFound);
        }
        if !full.is_dir() {
            return Err(StorageError::Io);
        }
        // remove_dir refuses a directory with anything in it.
        fs::remove_dir(full).map_err(|_| StorageError::Io)
    }

    fn set_executable(&mut self, path: &str, executable: bool) -> Result<(), StorageError> {
        use std::os::unix::fs::PermissionsExt;
        let mode = if executable { 0o755 } else { 0o644 };
        fs::set_permissions(self.root.join(path), fs::Permissions::from_mode(mode)).map_err(map_err)
    }
}

fn map_err(e: std::io::Error) -> StorageError {
    match e.kind() {
        std::io::ErrorKind::NotFound => StorageError::NotFound,
        _ => StorageError::Io,
    }
}
