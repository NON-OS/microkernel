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

//! Which files a carry source holds as the image laid them, asked of the
//! file service a folder at a time (OP_STORE_KEPT of the vfs: the names below
//! a folder the boot disk keeps with the bytes in memory) and kept, so a
//! folder is asked once. A folder the service would not answer for is
//! remembered with its reason: no file in it is laid, and the installer that
//! asked stops before it writes, rather than write a disk without the files
//! its programs read.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Default)]
pub struct LaidFolders {
    folders: BTreeMap<String, Vec<String>>,
    refused: Option<String>,
}

impl LaidFolders {
    pub fn new() -> LaidFolders {
        LaidFolders::default()
    }

    /// Whether `path` is as the image laid it. `ask(folder)` gives the names
    /// below the folder that the boot disk keeps as they are now, or why the
    /// service gave none; it is called once a folder.
    pub fn as_laid(
        &mut self,
        path: &str,
        ask: impl FnOnce(&str) -> Result<Vec<String>, String>,
    ) -> bool {
        let Some((folder, name)) = path.rsplit_once('/') else { return false };
        if !self.folders.contains_key(folder) {
            let names = ask(folder).unwrap_or_else(|why| {
                self.refused.get_or_insert(why);
                Vec::new()
            });
            self.folders.insert(String::from(folder), names);
        }
        self.folders[folder].iter().any(|n| n == name)
    }

    /// Why the service would not answer for a folder, the first such
    /// reason; None when it answered for every folder asked.
    pub fn refused(&self) -> Option<&str> {
        self.refused.as_deref()
    }
}
