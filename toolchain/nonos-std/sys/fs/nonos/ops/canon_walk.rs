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

// The walk canonicalize makes, the rule of realpath in the C library
// (nonos_musl overlay/src/misc/realpath.c with nonos/root_prefix.c), so
// both runtimes name a path the same: every prefix below the file root is
// asked of readlink and a link is replaced by its target, while a prefix at
// or above the root is taken as it stands, as the file service refuses a
// rooted caller every path outside its root. Pure over readlink and a stat
// that does not follow, so the host proofs walk every case.

use crate::ffi::OsString;
use crate::io;
use crate::path::{Component, Path, PathBuf};
use crate::vec::Vec;

// realpath gives up at the SYMLOOP_MAX link of one walk.
const LINKS_MAX: usize = 40;

enum Step {
    Up,
    Name(OsString),
}

/// `abs` with every link on its way replaced, `root` the file root of the
/// caller when it is held to one. Below its root a rooted caller may be
/// refused the readlink of a link it may not use, or of any link while the
/// file service shuts the link ops to it, so a refusal is not yet an answer:
/// a stat that does not follow decides. A link there, or a refused stat, is
/// an error; anything else is no link and the walk goes on. To any other
/// caller a refused readlink is the answer.
pub(super) fn walk(
    abs: &Path,
    root: Option<&Path>,
    mut readlink: impl FnMut(&Path) -> io::Result<PathBuf>,
    mut is_link: impl FnMut(&Path) -> io::Result<bool>,
) -> io::Result<PathBuf> {
    let mut left = Vec::new();
    push_front(&mut left, abs);
    let (mut out, mut links) = (PathBuf::from("/"), 0usize);
    while let Some(step) = left.pop() {
        let Step::Name(name) = step else {
            out.pop();
            continue;
        };
        let next = out.join(&name);
        if root.is_some_and(|r| r.starts_with(&next)) {
            out = next;
            continue;
        }
        match readlink(&next) {
            Ok(target) => {
                links = links.checked_add(1).filter(|&n| n < LINKS_MAX).ok_or_else(looped)?;
                if target.as_os_str().is_empty() {
                    return Err(io::Error::new(io::ErrorKind::NotFound, "empty link target"));
                }
                if target.is_absolute() {
                    out = PathBuf::from("/");
                }
                push_front(&mut left, &target);
            }
            Err(e) if e.kind() == io::ErrorKind::InvalidInput => out = next,
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && root.is_some() => {
                if is_link(&next)? {
                    return Err(e);
                }
                out = next;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

// `left` is taken from its end, so the first component of `p` goes last.
fn push_front(left: &mut Vec<Step>, p: &Path) {
    for c in p.components().rev() {
        match c {
            Component::Normal(n) => left.push(Step::Name(n.to_os_string())),
            Component::ParentDir => left.push(Step::Up),
            Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
        }
    }
}

fn looped() -> io::Error {
    io::Error::new(io::ErrorKind::FilesystemLoop, "too many links in the path")
}
