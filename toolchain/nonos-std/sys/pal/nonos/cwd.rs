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

// The working directory. NONOS keeps none for a capsule, so std holds it:
// the start header a launcher or a parent sends sets it before main, chdir
// changes it, and the VFS backend resolves every relative path against it.
// It is always absolute and lexically normal, with no "." or ".." left.

use crate::path::{Component, Path, PathBuf};
use crate::sync::Mutex;

static CWD: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn get() -> PathBuf {
    match CWD.lock() {
        Ok(cwd) => cwd.clone().unwrap_or_else(|| PathBuf::from("/")),
        Err(_) => PathBuf::from("/"),
    }
}

pub fn set(dir: PathBuf) {
    if let Ok(mut cwd) = CWD.lock() {
        *cwd = Some(dir);
    }
}

// `p` joined onto the working directory when relative, then normalised.
pub fn absolute(p: &Path) -> PathBuf {
    let joined = if p.is_absolute() { p.to_path_buf() } else { get().join(p) };
    let mut out = PathBuf::from("/");
    for comp in joined.components() {
        match comp {
            Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(n) => out.push(n),
        }
    }
    out
}
