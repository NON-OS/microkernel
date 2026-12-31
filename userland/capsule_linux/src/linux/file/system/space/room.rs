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

//! `of`: statfs room in 4 KiB blocks, the read-only root sized by its bytes with none
//! free, /home and /root by the home quota, other rw mounts by the shared scratch quota.

/* The room a mount has. */

use super::super::super::{private, resolve};
use super::super::declared::{PRIVATE, PRIVATE_NAMES};
use super::home_size::{home_bytes, home_names};
use super::quota::names_free;
use super::used::{copies, kept, under};

/* the block size of statfs, the page size tmpfs counts in. */
pub const BSIZE: u64 = 4096;

/*
 * Blocks in all, blocks free, inodes in all and inodes free, as statfs
 * reports them.
 */
pub struct Room {
    pub blocks: u64,
    pub free: u64,
    pub files: u64,
    pub files_free: u64,
}

/* The room on the mount with options `opts`, mounted at `point`. */
pub fn of(point: &str, opts: &str) -> Result<Room, i64> {
    let none = Room { blocks: 0, free: 0, files: 0, files_free: 0 };
    match (point, opts.starts_with("rw")) {
        ("/", _) => {
            let (bytes, entries) = under(resolve::key(b"/").as_bytes())?;
            Ok(Room { blocks: bytes.div_ceil(BSIZE), free: 0, files: entries, files_free: 0 })
        }
        /* The mounts of the home, /home and /root, have the quota of the home. */
        (p, true) if private::in_home(p.as_bytes()) => {
            let now = copies(under(&private::home_root().unwrap_or_default())?);
            Ok(Room {
                blocks: home_bytes() / BSIZE,
                free: home_bytes().saturating_sub(now.bytes) / BSIZE,
                files: home_names(),
                files_free: home_names().saturating_sub(now.names),
            })
        }
        /* The scratch mounts share one quota, of bytes and of names. */
        (_, true) => {
            let now = kept()?;
            Ok(Room {
                blocks: PRIVATE / BSIZE,
                free: PRIVATE.saturating_sub(now.bytes) / BSIZE,
                files: PRIVATE_NAMES,
                files_free: names_free(now),
            })
        }
        _ => Ok(none),
    }
}
