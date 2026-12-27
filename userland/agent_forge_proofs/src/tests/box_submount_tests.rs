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

//! A folder the box binds read-only is read-only all the way down: a
//! writable mount inside it does not stay writable in the box. The test
//! runs itself again in a user and mount namespace of its own, where it may
//! mount a tmpfs inside a toolchain folder, and has the box write there.

use std::fs;
use std::process::Command;
use std::time::Duration;

use agent_forge::jail::{run, Boxed};

use crate::scratch::Scratch;

/// Set in the copy run with the submount in place: the folder to work in.
const CHILD: &str = "NONOS_BOX_SUBMOUNT_CHILD";

/// What the copy does: has the box write into the submount, then says
/// whether the file is there.
#[test]
fn submount_child() {
    let Some(dir) = std::env::var_os(CHILD) else { return };
    let dir = std::path::PathBuf::from(dir);
    let (wt, stage, tool) = (dir.join("wt"), dir.join("stage"), dir.join("tool"));
    [wt.join("src"), stage.clone()].iter().for_each(|d| {
        fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    });
    let target = tool.join("sub/x");
    let write = format!("echo x > '{}'", target.display());
    let writes = ["src".to_string()];
    let tools = [tool.clone()];
    let b = Boxed { stage: &stage, worktree: &wt, writes: &writes, added: None, tools: &tools };
    let ran = run(&b, &["sh", "-c", &write], Duration::from_secs(20))
        .unwrap_or_else(|e| panic!("unshare: {e}"));
    println!("box {}", ran.output.trim());
    println!("written {}", target.exists());
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_mount_inside_a_read_only_folder_is_read_only_too() {
    let s = Scratch::new("box-submount");
    fs::create_dir_all(s.path().join("tool/sub")).unwrap_or_else(|e| panic!("{e}"));
    let exe = std::env::current_exe().unwrap_or_else(|e| panic!("{e}"));
    let out = Command::new("unshare")
        .args(["--map-root-user", "--mount", "--propagation", "private", "sh", "-c"])
        .arg("mount -t tmpfs tmpfs \"$1/tool/sub\" && exec \"$2\" --exact tests::box_submount_tests::submount_child --nocapture --test-threads 1")
        .args(["sub"])
        .arg(s.path())
        .arg(&exe)
        .env(CHILD, s.path())
        .output()
        .unwrap_or_else(|e| panic!("unshare: {e}"));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("written false"), "{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("Read-only file system"), "{text}");
}

/// The cap on the tasks of a box, in a file of its own.
#[path = "box_tasks_tests.rs"]
mod tasks;
