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

//! A stored file written, and what the store says of a name.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, VfsStream};
use nonos_libc::mk_getpid;

use super::super::root::Key;
use super::bytes::Fail;
use super::packed::{packed, packed_stat};
use super::stream::{Paged, Stream};

pub fn write(at: &Key, data: &[u8]) -> Result<(), Fail> {
    at.writable()?;
    vfs::write_file(mk_getpid(), at.as_bytes(), data)
}

/// The store keeps files, no directories: a key with keys below it is one,
/// /linux/bin as well. A shared name found missing is known after (missing.rs).
pub fn stat(at: &Key) -> Result<(u64, bool), Fail> {
    super::missing::through(at, || {
        super::listed::ask(at, vfs::stat)
            .or_else(|e| packed_stat(at).or_else(|| implicit_dir(at).map(|_| (0, true))).ok_or(e))
    })
}

/// A packed file is read-only and as old as the epoch: its pack keeps no time.
pub fn stat_full(at: &Key) -> Result<(u64, bool, u64, bool), Fail> {
    super::missing::through(at, || {
        let found = |e| packed_stat(at).or_else(|| implicit_dir(at).map(|_| (0, true))).ok_or(e);
        super::listed::ask(at, vfs::stat_full).or_else(|e| found(e).map(|(s, d)| (s, d, 0, false)))
    })
}

fn implicit_dir(at: &Key) -> Option<()> {
    let below = list(at).ok()?;
    let prefix = at.as_bytes();
    below.iter().any(|k| k.as_bytes().get(prefix.len()) == Some(&b'/')).then_some(())
}

/// The store's keys below `at`, and the packs' in the shared tree, as keys.
pub fn list(at: &Key) -> Result<Vec<String>, Fail> {
    let mut keys = super::listed::below(at);
    if let (Some(v), Ok(keys)) = (packed(at), keys.as_mut()) {
        let root = &at.0[..at.2];
        let packed = super::pack::list(v).into_iter().map(|p| [root, &p].concat());
        keys.extend(packed.filter_map(|k| String::from_utf8(k).ok()));
    }
    keys
}

/// A file opened for reading. A packed file with page digests is not read
/// here: each page is read and checked when it is first asked for.
pub fn open(at: &Key) -> Result<Stream, Fail> {
    VfsStream::open(mk_getpid(), at.as_bytes()).map(Stream::Store).or_else(|e| {
        let Some(visible) = packed(at) else { return Err(e) };
        if let Some((size, digest)) = super::pack::paged(visible) {
            return Ok(Stream::Paged(Paged::new(visible.to_vec(), digest, size)));
        }
        super::pack::read(visible, u32::MAX).unwrap_or(Err(e)).map(Stream::Packed)
    })
}
