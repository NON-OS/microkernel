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

//! The backup's file store (nonos_backup::disk) on vfs_pool: write, keep
//! (persist), read back whole, and rename over the old backup in one step.

use alloc::vec;
use alloc::vec::Vec;

use nonos_backup::disk::Disk;
use nonos_backup::wire::MAX_FILE;
use nonos_libc::mk_getpid;

use super::answer::Answer;
use super::load_ops::{open_existing, Opened};
use super::path::VAULT_DIR;
use super::persist::persist;
use super::save_ops::{close, mkdir, open_created, write_all};
use super::vfs::{call, HDR_LEN, OP_READ, OP_RENAME};

pub struct Vfs;

fn read_whole(fd: u32) -> Option<Vec<u8>> {
    let pid = mk_getpid();
    let mut body = Vec::with_capacity(12);
    body.extend_from_slice(&pid.to_le_bytes());
    body.extend_from_slice(&fd.to_le_bytes());
    body.extend_from_slice(&(MAX_FILE as u32 + 1).to_le_bytes());
    let mut rx = vec![0u8; HDR_LEN + 8 + MAX_FILE + 1];
    let Answer::Ok(total) = call(OP_READ, &body, &mut rx) else { return None };
    let data = rx.get(HDR_LEN + 4..total)?;
    (data.len() <= MAX_FILE).then(|| data.to_vec())
}

impl Disk for Vfs {
    fn write(&mut self, path: &[u8], data: &[u8]) -> bool {
        mkdir(VAULT_DIR);
        let Some(fd) = open_created(path) else { return false };
        let wrote = write_all(fd, data);
        close(fd);
        wrote.is_ok()
    }

    fn keep(&mut self, path: &[u8]) -> bool {
        persist(path).is_ok()
    }

    fn read(&mut self, path: &[u8]) -> Option<Vec<u8>> {
        let Opened::Fd(fd) = open_existing(path) else { return None };
        let data = read_whole(fd);
        close(fd);
        data
    }

    /// The replace of POSIX rename: `to`, if there, goes in the same step.
    fn rename(&mut self, from: &[u8], to: &[u8]) -> bool {
        let mut body = Vec::with_capacity(7 + from.len() + to.len());
        body.extend_from_slice(&mk_getpid().to_le_bytes());
        body.push(from.len() as u8);
        body.extend_from_slice(from);
        body.push(to.len() as u8);
        body.extend_from_slice(to);
        body.push(1);
        let mut rx = vec![0u8; 64];
        matches!(call(OP_RENAME, &body, &mut rx), Answer::Ok(_))
    }
}
