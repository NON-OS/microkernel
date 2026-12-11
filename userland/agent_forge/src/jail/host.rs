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

//! Running a program in a host box: new user, mount, network and pid
//! namespaces (`unshare`, as any user), and a new root built on an empty
//! staging folder holding the program folders of only the system, read-only, a
//! fresh /tmp, and the worktree at /tmp/wt, read-only but for each of the
//! the folders of the task bound back writable over it, and any toolchain the run
//! names, read-only at its own path. Nothing else of the machine,
//! no home and no other worktree, is in the box. Its network is its own
//! loopback, brought up (SIOCSIFFLAGS, through the python3 of the system where
//! there is one) so a server and its client can meet in the box. When the program ends or
//! runs out of time, the pid namespace ends and every process it started
//! ends with it.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::output::Capture;

/// What the box holds.
pub struct Boxed<'a> {
    /// An empty folder the root of the box is built on.
    pub stage: &'a Path,
    /// The worktree, seen in the box at /tmp/wt.
    pub worktree: &'a Path,
    /// The folders of the worktree the program may write.
    pub writes: &'a [String],
    /// Tests to run that are not part of the tree, seen read-only at /tmp/added.
    pub added: Option<&'a Path>,
    /// Toolchains the programs of the box may run, each seen read-only at its own
    /// path: a compiler kept in a home folder, say, that the box otherwise hides.
    pub tools: &'a [PathBuf],
}

#[derive(Debug)]
pub struct Ran {
    /// The exit status, or none when it was killed.
    pub status: Option<i32>,
    pub timed_out: bool,
    /// The end of what it wrote to stdout and stderr together.
    pub output: String,
}

impl Ran {
    pub fn passed(&self) -> bool {
        self.status == Some(0) && !self.timed_out
    }
}

const SCRIPT: &str = r#"set -e
root=$1; wt=$2; added=$3; shift 3
mount -n -t tmpfs tmpfs "$root"
for d in bin sbin lib lib32 lib64 usr etc opt nix; do
  if [ -d "/$d" ]; then
    mkdir -p "$root/$d"
    mount -n --rbind "/$d" "$root/$d"
    mount -n -o remount,ro,bind "$root/$d"
  fi
done
mkdir -p "$root/dev" "$root/proc" "$root/tmp/wt" "$root/tmp/added"
mount -n --rbind /dev "$root/dev"
mount -n -t proc proc "$root/proc"
while [ "$1" != "--" ]; do
  mkdir -p "$root$1"
  mount -n --rbind "$1" "$root$1"
  mount -n -o remount,ro,bind "$root$1"
  shift
done
shift
if command -v python3 >/dev/null 2>&1; then
  python3 -c 'import fcntl, socket, struct
s = socket.socket()
f = struct.unpack("16sH14x", fcntl.ioctl(s, 0x8913, struct.pack("16sH14x", b"lo", 0)))[1]
fcntl.ioctl(s, 0x8914, struct.pack("16sH14x", b"lo", f | 1))'
fi
mount -n --bind "$wt" "$root/tmp/wt"
mount -n -o remount,ro,bind "$root/tmp/wt"
if [ -n "$added" ]; then
  mount -n --bind "$added" "$root/tmp/added"
  mount -n -o remount,ro,bind "$root/tmp/added"
fi
while [ "$1" != "--" ]; do
  mount -n --bind "$wt/$1" "$root/tmp/wt/$1"
  mount -n -o remount,rw,bind "$root/tmp/wt/$1"
  shift
done
shift
exec chroot "$root" /bin/sh -c 'cd /tmp/wt && exec "$@"' box "$@"
"#;

/// Runs `argv` in the box for at most `limit`. Each of the task folders
/// must already exist in the worktree, and the stage must be an empty folder.
pub fn run(b: &Boxed, argv: &[&str], limit: Duration) -> io::Result<Ran> {
    let added = b.added.map(|p| p.display().to_string()).unwrap_or_default();
    let mut child = Command::new("unshare")
        .args([
            "--map-root-user",
            "--mount",
            "--net",
            "--pid",
            "--fork",
            "--kill-child",
            "--propagation",
            "private",
        ])
        .args(["sh", "-c", SCRIPT, "box"])
        .arg(b.stage)
        .arg(b.worktree)
        .arg(added)
        .args(b.tools)
        .arg("--")
        .args(b.writes)
        .arg("--")
        .args(argv)
        .env("HOME", "/tmp")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("PYTHONPATH", "/tmp/wt:/tmp/wt/src")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let capture = Capture::start(&mut child);
    let since = Instant::now();
    let (status, timed_out) = loop {
        if let Some(s) = child.try_wait()? {
            break (s.code(), false);
        }
        if since.elapsed() > limit {
            child.kill()?;
            child.wait()?;
            break (None, true);
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    Ok(Ran { status, timed_out, output: capture.finish() })
}
