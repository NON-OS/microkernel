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

use alloc::string::String;
use alloc::vec::Vec;

/// The names the store holds on the smallest machine; a larger budget
/// carries more (budget_size.rs names_for).
pub(super) const MAX_FILES: usize = 8192;
pub(super) const MAX_OPEN_FDS: usize = 1024;
/// The most handles one owner holds open at once, so no one client takes them
/// all; a Linux run holds one a package, about 150 for a Qt or GTK 4 app.
pub const PER_OWNER_FDS: usize = MAX_OPEN_FDS / 2;
/// The largest file: a program up to the PROGRAM_MAX of capsule_linux (256 MiB).
pub(super) const MAX_FILE_BYTES: usize = 1 << 28;

pub use super::store_error::StoreError;

// How a seek offset is anchored; the wire encoding stays in the protocol
// layer, the store only sees the resolved intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekWhence {
    Set,
    Cur,
    End,
}

pub(super) type StoreResult<T> = Result<T, StoreError>;

pub(super) struct File {
    pub(super) name: String,
    pub(super) data: Vec<u8>,
    pub(super) is_dir: bool,
    /*
     * Last-modified wall-clock time in unix milliseconds, stamped at creation
     * and refreshed on every write.
     */
    pub(super) mtime: u64,
    /*
     * Last access and birth, in the same units (times.rs keeps both).
     */
    pub(super) atime: u64,
    pub(super) btime: u64,
    /*
     * Unix-style permission bits; only the owner-write bit (0o200) is
     * enforced, at an open that asks to write and at a truncate by path.
     */
    pub(super) mode: u16,
    /*
     * The pid that created the file, as the kernel stamped it on the request.
     * Persisting a file to the block store is the project right alone; files
     * staged from the package store carry zero and nobody persists them.
     */
    pub(super) owner: u32,
    /*
     * A package entry served from the device (blk::streamed): every read is
     * a read of the device and `data` stays empty. `None` for every other
     * file.
     */
    pub(super) streamed: Option<crate::blk::streamed::Extent>,
    /// The inode number, fixed for the life of the file (ino.rs).
    pub(super) ino: u64,
}

// Default permissions for a new file and a new directory.
pub(super) const MODE_FILE: u16 = 0o644;
pub(super) const MODE_DIR: u16 = 0o755;
// Owner-write bit; its absence makes a file read-only.
pub(super) const MODE_WRITE: u16 = 0o200;

impl File {
    /*
     * Build a file stamped with the current time and default permissions.
     */
    pub(super) fn new(name: String, data: Vec<u8>, is_dir: bool, owner: u32) -> Self {
        let mode = if is_dir { MODE_DIR } else { MODE_FILE };
        let (now, ino) = (super::time::now_ms(), super::ino::next());
        let (mtime, atime, btime, streamed) = (now, now, now, None);
        File { name, data, is_dir, mtime, atime, btime, mode, owner, streamed, ino }
    }
}

pub(super) struct OpenFd {
    pub(super) file_idx: usize,
    pub(super) owner_pid: u32,
    pub(super) pos: usize,
    pub(super) append: bool,
    pub(super) writable: bool,
    pub(super) lock: super::lock::Lock,
    /// Which open of the store made it, counting up (close_last.rs).
    pub(super) opened: u64,
}

pub struct Store {
    pub(super) files: Vec<File>,
    /// The places in `files`, sorted by name, kept beside it by every
    /// change (lookup.rs).
    pub(super) order: Vec<u32>,
    pub(super) fds: Vec<Option<OpenFd>>,
    /// The generation each slot was last opened in (fd_gen.rs).
    pub(super) fd_gens: Vec<u16>,
    /// How many opens the store has served, for OpenFd::opened.
    pub(super) opens: u64,
    pub(super) journal: Vec<(u64, String)>,
    /// /pkg, the package drive, served apart from the files above.
    pub(super) pkg: crate::pkg::Pkg,
    /// /toolchains, the bundles of the tools partition, served the same way.
    pub(super) bundles: crate::bundles::Shelf,
    /// The symbolic links, apart from `files` (links.rs).
    pub(super) links: super::links::Links,
    /// The uptime of the last sweep of a full rooted pool (rooted/sweep.rs).
    pub(super) link_swept: Option<i64>,
    /// Installs not yet whole, held apart from `files` (install.rs).
    pub(super) staged: Vec<super::install::Staged>,
}
