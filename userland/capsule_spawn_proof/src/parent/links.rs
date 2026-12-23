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

//! A symbolic link made, read, stat'd with and without following, walked
//! by canonicalize and removed, through std::fs over the vfs link ops, and
//! each refusal the store gives read by its kind. The link is made by the
//! vfs request itself (vfs_link.rs); every other step goes through std.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const LINKS: &str = "/tmp/spawn_proof/links";

pub(super) fn symbolic_links() -> Result<String, String> {
    let _ = fs::remove_dir_all(LINKS);
    let result = check(Path::new(LINKS));
    let _ = fs::remove_dir_all(LINKS);
    result
}

fn check(base: &Path) -> Result<String, String> {
    let (file, link, deep, dl) =
        (base.join("f"), base.join("l"), base.join("sub/deep"), base.join("dl"));
    fs::create_dir_all(&deep).map_err(|e| format!("mkdir {}: {e}", deep.display()))?;
    fs::write(&file, b"linked").map_err(|e| format!("write: {e}"))?;
    link_to(Path::new("f"), &link)?;
    link_to(&deep, &dl)?;
    let target = fs::read_link(&link).map_err(|e| format!("read_link: {e}"))?;
    if target != Path::new("f") {
        return Err(format!("read_link gave {}, made with f", target.display()));
    }
    let lstat = fs::symlink_metadata(&link).map_err(|e| format!("symlink_metadata: {e}"))?;
    let stat = fs::metadata(&link).map_err(|e| format!("metadata: {e}"))?;
    if !lstat.file_type().is_symlink() || !stat.is_file() {
        return Err("symlink_metadata is no link, or metadata does not follow".into());
    }
    let read = fs::read(&link).map_err(|e| format!("read through link: {e}"))?;
    let listed = fs::read_dir(base).map_err(|e| format!("read_dir: {e}"))?;
    let entry = listed.flatten().find(|e| e.file_name() == "l");
    let entry_link = entry.and_then(|e| e.metadata().ok()).is_some_and(|m| m.is_symlink());
    if read != b"linked" || !entry_link {
        return Err("read through the link, or its entry metadata, is wrong".into());
    }
    let canon = |p: &Path| fs::canonicalize(p).map_err(|e| format!("canonicalize: {e}"));
    let up = canon(&dl.join(".."))?;
    if canon(&link)? != file || up != base.join("sub") {
        return Err(format!("canonicalize through dl/.. gave {}", up.display()));
    }
    refusals(base, &file, &link)?;
    fs::remove_dir_all(&dl).map_err(|e| format!("remove_dir_all of a link: {e}"))?;
    if !deep.is_dir() || dl.symlink_metadata().is_ok() {
        return Err("remove_dir_all of a link touched its target or kept the link".into());
    }
    Ok("made, read back, lstat'd, followed, canonicalized through dl/.., refused 4 ways".into())
}

// Each refusal of the link store, by the kind std reads it as.
fn refusals(base: &Path, file: &Path, link: &Path) -> Result<(), String> {
    let cases: [(&str, ErrorKind, std::io::Result<()>); 4] = [
        (
            "outside /tmp",
            ErrorKind::PermissionDenied,
            make(Path::new("f"), Path::new("/spawn_proof.l")),
        ),
        ("over a link", ErrorKind::AlreadyExists, make(Path::new("f"), link)),
        ("read_link of a file", ErrorKind::InvalidInput, fs::read_link(file).map(drop)),
        ("hard link", ErrorKind::Unsupported, fs::hard_link(file, base.join("h"))),
    ];
    for (what, want, got) in cases {
        match got {
            Err(e) if e.kind() == want => {}
            other => return Err(format!("{what}: {other:?}, wanted {want:?}")),
        }
    }
    Ok(())
}

fn link_to(target: &Path, at: &Path) -> Result<(), String> {
    make(target, at).map_err(|e| format!("symlink {}: {e}", at.display()))
}

fn make(target: &Path, at: &Path) -> std::io::Result<()> {
    super::vfs_link::symlink(target, at)
}
