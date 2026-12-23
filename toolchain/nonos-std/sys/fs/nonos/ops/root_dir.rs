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

// A rooted caller and the folders at or above its file root. The root gate
// refuses such a caller every request outside its root, the folders above
// it included (capsule_vfs server/fs_gate/rooted.rs inside), yet each of
// them is a folder, as the root lives in it. create_dir_all of std asks a
// mkdir and then an is_dir of each folder it meets, so a path a caller on
// Linux makes with no error failed at the first folder above the root.
// realpath of the C library and canon_walk.rs take such a folder as it
// stands, and so does this: the service is asked first, its answer wins,
// and only its refusal at a folder that holds the root is read as the
// folder that is there. A refusal anywhere else stays a refusal.

use crate::io;
use crate::path::{Path, PathBuf};
use crate::sys::pal::errno::EEXIST;

/// Whether `abs`, absolute and lexically normal, is `root` or a folder
/// above it, by whole names.
pub(crate) fn holds_root(abs: &Path, root: Option<&Path>) -> bool {
    root.is_some_and(|r| r.starts_with(abs))
}

/// What a mkdir of `abs` answers, `asked` the answer of the service: a
/// refusal at a folder that holds the root is EEXIST, as that folder is
/// there. `root` is asked only then.
pub(crate) fn made(
    abs: &Path,
    asked: io::Result<()>,
    root: impl FnOnce() -> Option<PathBuf>,
) -> io::Result<()> {
    match asked {
        Err(e) if refused(&e) && holds_root(abs, root().as_deref()) => {
            Err(io::Error::from_raw_os_error(EEXIST))
        }
        asked => asked,
    }
}

/// What a stat of `abs` answers, `asked` the answer of the service: a
/// refusal at a folder that holds the root is that folder, `folder()`.
pub(crate) fn found<T>(
    abs: &Path,
    asked: io::Result<T>,
    root: impl FnOnce() -> Option<PathBuf>,
    folder: impl FnOnce() -> T,
) -> io::Result<T> {
    match asked {
        Err(e) if refused(&e) && holds_root(abs, root().as_deref()) => Ok(folder()),
        asked => asked,
    }
}

fn refused(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied
}
