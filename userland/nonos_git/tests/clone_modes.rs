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
//! A clone keeps the two modes git records beyond a plain file: the
//! executable bit and the gitlink (a submodule's commit). Real git makes the
//! repository and the pack; after the clone git must find nothing changed.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

use common::{git, git_available, Scratch};

use nonos_git::{clone_into, CloneRequest, ObjectId};

/// The commit a submodule entry names. It is never fetched: a gitlink is
/// only an id in the tree.
const SUB: &str = "1111111111111111111111111111111111111111";

fn pack_of(dir: &std::path::Path) -> Vec<u8> {
    let objects = git(dir, &["rev-list", "--objects", "HEAD"]);
    let ids: String = objects.lines().map(|l| format!("{}\n", &l[..40])).collect();
    let mut child = Command::new("git")
        .args(["pack-objects", "--stdout", "-q"])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("git pack-objects");
    use std::io::Write;
    child.stdin.take().unwrap().write_all(ids.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    out.stdout
}

#[test]
fn the_executable_bit_and_gitlinks_survive_a_clone() {
    if !git_available() {
        return;
    }
    let source = Scratch::new("clone_modes_src");
    let src = &source.path;
    git(src, &["init", "--quiet", "-b", "main"]);
    fs::write(src.join("run.sh"), "#!/bin/sh\necho hi\n").unwrap();
    fs::set_permissions(src.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(src.join("notes"), "plain\n").unwrap();
    git(src, &["add", "run.sh", "notes"]);
    git(src, &["update-index", "--add", "--cacheinfo", &format!("160000,{SUB},sub")]);
    git(src, &["-c", "user.name=t", "-c", "user.email=t@e", "commit", "--quiet", "-m", "modes"]);
    let head = git(src, &["rev-parse", "HEAD"]).trim().to_string();

    let target = Scratch::new("clone_modes_dst");
    let mut storage = target.storage();
    let request = CloneRequest {
        git_dir: ".git",
        work_tree: "",
        head: ObjectId::from_hex(&head).unwrap(),
        branch: "main",
        shallow: false,
        url: None,
    };
    clone_into(&mut storage, &request, &pack_of(src)).expect("clone");

    let mode = |p: &str| fs::metadata(target.path.join(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode("run.sh"), 0o755, "the script is executable");
    assert_eq!(mode("notes") & 0o111, 0, "the plain file is not");
    assert!(target.path.join("sub").is_dir(), "the submodule's directory is made");

    let dst = &target.path;
    git(dst, &["fsck", "--strict"]);
    assert_eq!(git(dst, &["ls-files", "-s"]), git(src, &["ls-files", "-s"]), "the same index");
    let status = git(dst, &["-c", "core.filemode=true", "status", "--porcelain"]);
    assert!(status.trim().is_empty(), "unexpected status: {status}");
}
