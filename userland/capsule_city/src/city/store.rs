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
//! The flight recorder on disk: every log the city writes, kept under
//! /home/.city as <log id in hex>.nevl, written whole every half minute it
//! has grown and when it becomes the parent of a fork, then persisted. A step the
//! file system refuses is named, and tried again at the next save.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_eventlog::LogHeader;
use nonos_libc::{mk_getpid, mk_keeping};

use super::save_steps::{due, save_steps, Files};

pub const DIR: &[u8] = b"/home/.city";
pub const SAVE_EVERY_MS: u64 = 30_000;

/// The path a log with `id` is kept at.
pub fn path_of(id: &[u8; 16]) -> Vec<u8> {
    let mut p = Vec::from(DIR);
    p.push(b'/');
    for b in id {
        p.extend_from_slice(&[hex(b >> 4), hex(b & 0xF)]);
    }
    p.extend_from_slice(b".nevl");
    p
}

fn hex(n: u8) -> u8 {
    if n < 10 {
        b'0' + n
    } else {
        b'a' + n - 10
    }
}

#[derive(Default)]
pub struct Store {
    saved_len: usize,
    saved_at: u64,
}

impl Store {
    pub fn new() -> Store {
        Store::default()
    }

    /// Saves `log` if it grew and the last save is old enough. A save that
    /// fails is named, and tried again at the next look.
    pub fn tend(&mut self, log: &[u8], now: u64) -> Result<(), &'static str> {
        self.save_if(log, now, false)
    }

    /// Saves `log` as the window closes, if it grew since the last save.
    pub fn closing(&mut self, log: &[u8], now: u64) -> Result<(), &'static str> {
        self.save_if(log, now, true)
    }

    fn save_if(&mut self, log: &[u8], now: u64, closing: bool) -> Result<(), &'static str> {
        if due(log.len(), self.saved_len, (self.saved_at, now, SAVE_EVERY_MS), closing) {
            save(log)?;
            self.saved_len = log.len();
            self.saved_at = now;
        }
        Ok(())
    }

    /// A fork began: the log it was cut from is saved now, and the new one
    /// is saved at the next chance.
    pub fn forked(&mut self, parent: &[u8]) -> Result<(), &'static str> {
        self.saved_len = 0;
        self.saved_at = 0;
        save(parent)
    }
}

/// Writes `log` under DIR, and keeps it past this boot when the boot keeps
/// anything (save_steps.rs: beside the last save, then over it). On an
/// amnesic boot it is written for this session recordings and not asked to
/// be kept: the vfs would refuse, rightly, and that refusal is the choice of
/// the boot, not a failure to report.
pub fn save(log: &[u8]) -> Result<(), &'static str> {
    let id = LogHeader::decode(log).map_err(|_| "not a NEVL log")?.log_id;
    let mut files = Vfs(mk_getpid());
    save_steps(&mut files, DIR, &path_of(&id), log, mk_keeping())
}

/// The file service, as this process.
struct Vfs(u32);

impl Files for Vfs {
    fn exists(&mut self, path: &[u8]) -> bool {
        vfs::stat(self.0, path).is_ok()
    }
    fn make_dir(&mut self, dir: &[u8]) -> Result<(), &'static str> {
        vfs::mkdir(self.0, dir)
    }
    fn unlink(&mut self, path: &[u8]) -> Result<(), &'static str> {
        vfs::unlink(self.0, path)
    }
    fn write(&mut self, path: &[u8], data: &[u8]) -> Result<(), &'static str> {
        vfs::write_file(self.0, path, data)
    }
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), &'static str> {
        vfs::rename(self.0, from, to)
    }
    fn persist(&mut self, path: &[u8]) -> Result<(), &'static str> {
        vfs::persist(self.0, path)
    }
}
