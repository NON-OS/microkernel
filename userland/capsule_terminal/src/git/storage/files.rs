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
//! File operations over the VFS client.

extern crate alloc;

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_git::StorageError;

use super::vfs_storage::VfsStorage;

/// Bound on a single read. A git object or index far exceeds anything a
/// terminal session writes, and a bound keeps one call from being asked for
/// unbounded memory.
const MAX_READ: u32 = 8 * 1024 * 1024;

pub(super) fn read(s: &VfsStorage, path: &str) -> Result<Vec<u8>, StorageError> {
    let full = s.full(path);
    // One byte past the bound, so a longer file is refused, never handed on cut.
    let bytes = vfs::read_file(s.owner, full.as_bytes(), MAX_READ + 1)
        .map_err(|_| StorageError::NotFound)?;
    match bytes.len() > MAX_READ as usize {
        true => Err(StorageError::Io),
        false => Ok(bytes),
    }
}

/// Up to `len` bytes from `offset`, through one stream: opened, moved to
/// `offset`, read in the VFS's chunks, closed on drop. Not bound by
/// MAX_READ, since only the window asked for is held.
pub(super) fn read_at(
    s: &VfsStorage,
    path: &str,
    offset: u64,
    len: usize,
) -> Result<Vec<u8>, StorageError> {
    let full = s.full(path);
    let len = u32::try_from(len).map_err(|_| StorageError::Io)?;
    let mut stream =
        vfs::VfsStream::open(s.owner, full.as_bytes()).map_err(|_| StorageError::NotFound)?;
    stream.read_window(offset, len).map_err(|_| StorageError::Io)
}

pub(super) fn write(s: &VfsStorage, path: &str, data: &[u8]) -> Result<(), StorageError> {
    let full = s.full(path);
    if let Some(parent) = full.rfind('/') {
        // The VFS creates no parents, so a nested object path needs them made
        // first; an existing directory is not an error.
        let _ = super::dirs::mkdir_parents(s, &full[..parent]);
    }
    vfs::write_file(s.owner, full.as_bytes(), data).map_err(|_| StorageError::Io)
}

pub(super) fn exists(s: &VfsStorage, path: &str) -> bool {
    let full = s.full(path);
    vfs::stat_full(s.owner, full.as_bytes()).is_ok()
}

/// The VFS answers a failed unlink with a message, not a kind, so the stat
/// first is what lets a missing file read as `NotFound` and a directory be
/// refused before the VFS is asked to unlink one.
pub(super) fn remove(s: &VfsStorage, path: &str) -> Result<(), StorageError> {
    let full = s.full(path);
    match vfs::stat_full(s.owner, full.as_bytes()) {
        Err(_) => Err(StorageError::NotFound),
        Ok((_, true, _, _)) => Err(StorageError::Io),
        Ok(_) => vfs::unlink(s.owner, full.as_bytes()).map_err(|_| StorageError::Io),
    }
}

pub(super) fn set_executable(
    s: &VfsStorage,
    path: &str,
    executable: bool,
) -> Result<(), StorageError> {
    let full = s.full(path);
    let mode = if executable { 0o755 } else { 0o644 };
    vfs::chmod(s.owner, full.as_bytes(), mode).map_err(|_| StorageError::Io)
}

pub(super) fn is_dir(s: &VfsStorage, path: &str) -> bool {
    let full = s.full(path);
    matches!(vfs::stat_full(s.owner, full.as_bytes()), Ok((_, true, _, _)))
}
