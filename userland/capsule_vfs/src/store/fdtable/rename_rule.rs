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

//! What a rename does, decided from the two names and what each one is.
//!
//! The rules are rename(2)'s, the ones std::fs::rename promises and that
//! cargo, rustc and git build atomic writes on: write a temporary, then
//! rename it over the real name.
//! - The new name, if taken, is replaced in the same step, so no reader
//!   sees it missing: a file by a file, an empty directory by a directory.
//! - A file never replaces a directory (EISDIR), nor a directory a file
//!   (ENOTDIR), nor anything a directory that still has entries (ENOTEMPTY).
//! - A directory never moves inside itself (EINVAL): its entries would be
//!   renamed under a name that no longer exists. Nor does a file move below
//!   its own name (ENOTDIR): the new path runs through it as a directory.
//! - Old and new the same entry is a rename that changes nothing.
//! - The root is neither renamed nor replaced (EINVAL).
//!
//! Pure, so kernel_proofs tests it on the host (mod vfs_rename).

/// What a name is in the store.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Is {
    File,
    Dir,
}

/// What a rename that is allowed does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rename {
    /// Old and new are one entry.
    Nothing,
    /// The new name is free: the old entry takes it.
    Move,
    /// The new name's entry goes, then the old entry takes the name.
    Replace,
}

/// Why a rename is refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    NotFound,
    Inval,
    IsDir,
    NotDir,
    NotEmpty,
}

/// The rename of `old` (`old_is`, None when absent) to `new` (`new_is`;
/// `new_has_entries` when it is a directory with anything below it).
pub fn decide(old: &str, new: &str, old_is: Option<Is>, new_is: Option<Is>, new_has_entries: bool) -> Result<Rename, Refused> {
    if old == "/" || new == "/" {
        return Err(Refused::Inval);
    }
    let Some(old_is) = old_is else {
        return Err(Refused::NotFound);
    };
    if old == new {
        return Ok(Rename::Nothing);
    }
    if inside(new, old) {
        return Err(if old_is == Is::Dir { Refused::Inval } else { Refused::NotDir });
    }
    match (old_is, new_is) {
        (_, None) => Ok(Rename::Move),
        (Is::File, Some(Is::File)) => Ok(Rename::Replace),
        (Is::File, Some(Is::Dir)) => Err(Refused::IsDir),
        (Is::Dir, Some(Is::File)) => Err(Refused::NotDir),
        (Is::Dir, Some(Is::Dir)) if new_has_entries => Err(Refused::NotEmpty),
        (Is::Dir, Some(Is::Dir)) => Ok(Rename::Replace),
    }
}

/// True when `path` lies strictly below the directory `dir`.
pub fn inside(path: &str, dir: &str) -> bool {
    path.len() > dir.len() && path.starts_with(dir) && path.as_bytes()[dir.len()] == b'/'
}
