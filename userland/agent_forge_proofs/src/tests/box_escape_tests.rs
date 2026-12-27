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

//! What a program in a box must not do though it is root in its own
//! namespaces: climb out of its root to the host (the chroot escape),
//! make its read-only worktree writable again, or reach the devices of the host.

use std::fs;
use std::time::Duration;

use agent_forge::jail::{run, Boxed, Ran};

use crate::scratch::Scratch;

fn in_box(scratch: &Scratch, argv: &[&str]) -> Ran {
    let wt = scratch.path().join("wt");
    let stage = scratch.path().join("stage");
    [wt.join("src"), wt.join("tests"), stage.clone()].iter().for_each(|d| {
        fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    });
    let writes = ["src".to_string()];
    let b = Boxed { stage: &stage, worktree: &wt, writes: &writes, added: None, tools: &[] };
    run(&b, argv, Duration::from_secs(20)).unwrap_or_else(|e| panic!("unshare: {e}"))
}

/// A file outside the box the escape looks for.
fn marker(s: &Scratch) -> String {
    let at = s.path().join("outside");
    fs::write(&at, "reached\n").unwrap_or_else(|e| panic!("{e}"));
    at.display().to_string()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_chroot_inside_the_box_does_not_reach_the_host() {
    let s = Scratch::new("box-chroot");
    let at = marker(&s);
    let escape = format!(
        "import os\ntry:\n    os.mkdir('/tmp/x')\n    os.chroot('/tmp/x')\n    \
for _ in range(64):\n        os.chdir('..')\n    os.chroot('.')\n    \
print(open('{at}').read())\nexcept OSError as e:\n    print('held', e)\n"
    );
    let ran = in_box(&s, &["python3", "-c", &escape]);
    assert!(!ran.output.contains("reached"), "{}", ran.output);
    assert!(ran.output.contains("held"), "{}", ran.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_old_root_is_gone() {
    let s = Scratch::new("box-oldroot");
    let at = marker(&s);
    let look = format!("cat /proc/1/root{at} || cat /.old{at} || echo none");
    let ran = in_box(&s, &["sh", "-c", &look]);
    assert!(!ran.output.contains("reached"), "{}", ran.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_worktree_cannot_be_made_writable_again() {
    let s = Scratch::new("box-remount");
    let ran = in_box(
        &s,
        &["sh", "-c", "mount -o remount,rw,bind /tmp/wt; umount /tmp/wt; echo x > /tmp/wt/tests/x"],
    );
    assert!(!ran.passed(), "{}", ran.output);
    assert!(!s.path().join("wt/tests/x").exists(), "{}", ran.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_box_has_its_own_few_devices() {
    let s = Scratch::new("box-dev");
    let ran = in_box(&s, &["sh", "-c", "ls -A /dev | tr '\\n' ' '"]);
    assert!(ran.passed(), "{}", ran.output);
    let mut seen: Vec<&str> = ran.output.split_whitespace().collect();
    seen.sort_unstable();
    let mut want = [
        "fd", "full", "null", "ptmx", "pts", "random", "shm", "stderr", "stdin", "stdout",
        "urandom", "zero",
    ];
    want.sort_unstable();
    assert_eq!(seen, want);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_box_has_its_own_ipc_namespace() {
    let s = Scratch::new("box-ipc");
    let host = fs::read_link("/proc/self/ns/ipc").unwrap_or_else(|e| panic!("{e}"));
    let ran = in_box(&s, &["readlink", "/proc/self/ns/ipc"]);
    assert!(ran.passed(), "{}", ran.output);
    assert!(ran.output.starts_with("ipc:["), "{}", ran.output);
    assert_ne!(
        ran.output.trim(),
        host.display().to_string(),
        "the host's System V IPC is not shared"
    );
}
