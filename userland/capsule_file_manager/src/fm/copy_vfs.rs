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

//! The vfs behind a large copy (copy_job.rs): the source is read on one
//! open stream, the copy written on one open fd made only where no file of
//! that name is, and taking the copy away closes the fd and unlinks it.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, VfsStream, VfsWriter};

use super::copy_job::{begin, CopyJob, Sink, Source};

pub struct VfsSource(VfsStream);

impl Source for VfsSource {
    fn read(&mut self, want: usize, out: &mut Vec<u8>) -> Result<usize, &'static str> {
        self.0.read_into(want.min(u32::MAX as usize) as u32, out)
    }
}

pub struct VfsSink {
    writer: VfsWriter,
    owner_pid: u32,
    path: Vec<u8>,
}

impl Sink for VfsSink {
    fn append(&mut self, data: &[u8]) -> Result<(), &'static str> {
        self.writer.append(data)
    }

    fn remove(self) {
        let VfsSink { writer, owner_pid, path } = self;
        drop(writer);
        let _ = vfs::unlink(owner_pid, &path);
    }
}

/// A copy of one file running on the vfs.
pub type FileCopy = CopyJob<VfsSource, VfsSink>;

/// Start copying `src`, of `size` bytes, to `dest` for `owner_pid`, the
/// store's free space read first; the status words when it is refused.
pub fn start_copy(
    owner_pid: u32,
    src: &str,
    size: u64,
    dest: String,
) -> Result<FileCopy, &'static [u8]> {
    let free = vfs::usage_space(owner_pid).ok().and_then(|(_, space)| space).map(|(_, free)| free);
    let path = Vec::from(dest.as_bytes());
    begin(
        size,
        free,
        dest,
        || VfsStream::open(owner_pid, src.as_bytes()).map(VfsSource),
        || {
            VfsWriter::create_new(owner_pid, &path).map(|writer| VfsSink {
                writer,
                owner_pid,
                path: path.clone(),
            })
        },
    )
}
