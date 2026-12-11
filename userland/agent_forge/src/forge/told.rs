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

//! What the coder was last told about the failed attempt of a task, kept in the
//! the folder of run so a resumed run tells the next attempt the same, rather
//! than asking it as if nothing had been tried.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn at(dir: &Path, task: u16) -> PathBuf {
    dir.join("told").join(format!("{task}.txt"))
}

/// Keeps `text` as the next attempt of what task `task` is told.
pub fn keep_told(dir: &Path, task: u16, text: &str) -> io::Result<()> {
    let path = at(dir, task);
    let new = path.with_extension("new");
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(&new, text)?;
    fs::rename(new, path)
}

/// What task the next attempt of `task` is to be told, if an attempt failed.
pub fn told_of(dir: &Path, task: u16) -> io::Result<Option<String>> {
    match fs::read_to_string(at(dir, task)) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
