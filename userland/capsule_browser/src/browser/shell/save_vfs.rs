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

//! The Downloads folder as the file server keeps it, for `save_dl`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::dl_words::OFFLINE;
use super::save_dl::{save_in, Folder};
use super::store::gate;
use super::types::Kept;

const DIR: &str = "/home/Downloads";

/// Writes `body` into the Downloads folder under `name` (`save_dl::save_in`).
pub fn save(name: &str, body: &[u8]) -> Result<(String, Kept), &'static str> {
    save_in(&mut Vfs { pid: mk_getpid() }, name, body)
}

struct Vfs {
    pid: u32,
}

impl Vfs {
    fn path(&self, name: &str) -> String {
        format!("{DIR}/{name}")
    }
}

impl Folder for Vfs {
    fn ready(&mut self) -> Result<(), &'static str> {
        if !gate::live() || self.pid == 0 {
            return Err(OFFLINE);
        }
        if let Err(err) = vfs::mkdir(self.pid, DIR.as_bytes()) {
            gate::note(err);
        }
        if !gate::live() {
            return Err(OFFLINE);
        }
        Ok(())
    }

    fn names(&mut self) -> Result<Vec<String>, &'static str> {
        let prefix = format!("{DIR}/");
        let listed = vfs::list_paths(self.pid, prefix.as_bytes()).map_err(note)?;
        Ok(listed
            .iter()
            .filter_map(|p| p.strip_prefix(prefix.as_str()))
            .map(|rest| String::from(rest.split('/').next().unwrap_or("")))
            .collect())
    }

    fn write_new(&mut self, name: &str, body: &[u8]) -> Result<bool, &'static str> {
        vfs::write_new(self.pid, self.path(name).as_bytes(), body).map_err(note)
    }

    fn keep(&mut self, name: &str) -> Result<(), &'static str> {
        let pid = self.pid;
        let kept = vfs::persist(pid, self.path(name).as_bytes());
        if let Err(err) = kept {
            gate::note(err);
        }
        kept
    }

    fn remove(&mut self, name: &str) {
        let _ = vfs::unlink(self.pid, self.path(name).as_bytes());
    }
}

fn note(err: &'static str) -> &'static str {
    gate::note(err);
    err
}
