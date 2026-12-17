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

//! The cap on the tasks of a box. RLIMIT_NPROC set inside the new user
//! namespace counts only the tasks of that namespace, so for a forge run as
//! an ordinary user it caps the box and nothing else: the script sets it
//! before it drops every capability, and the box cannot raise it again.
//! The kernel exempts host root from RLIMIT_NPROC, so a forge run as root
//! puts each box in a pids cgroup of its own, under the one the forge runs
//! in, with pids.max at the cap; where it cannot make one, it runs no box.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// The processes and threads one box may hold at once.
pub const MAX_TASKS: u32 = 4096;

static NEXT: AtomicU32 = AtomicU32::new(0);

/// Puts the shell in the cgroup whose cgroup.procs is $1, then runs the rest:
/// every process the box starts after it is in the cgroup.
const JOIN: &str = r#"echo $$ > "$1" && shift && exec "$@""#;

/// A pids cgroup made for one box, removed when dropped.
pub struct Group(PathBuf);

/// The group a box goes in when the forge runs as host root; none otherwise.
pub(super) fn take() -> io::Result<Option<Group>> {
    let status = fs::read_to_string("/proc/self/status")?;
    let real = status.lines().find_map(|l| l.strip_prefix("Uid:")?.split_whitespace().next());
    // Root of a user namespace an ordinary user made is still that user to
    // the kernel, and RLIMIT_NPROC caps it.
    let uid_map = fs::read_to_string("/proc/self/uid_map")?;
    let host = uid_map.lines().any(|l| l.split_whitespace().take(2).eq(["0", "0"]));
    if real != Some("0") || !host {
        return Ok(None);
    }
    make(Path::new("/sys/fs/cgroup"), &fs::read_to_string("/proc/self/cgroup")?).map(Some)
}

/// Makes the group under the pids cgroup `mine` (as /proc/self/cgroup
/// says it) names, in the hierarchy mounted at `sys`: v1 at sys/pids, v2 at
/// sys itself or at sys/unified.
pub fn make(sys: &Path, mine: &str) -> io::Result<Group> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("forge-box-{}-{n}", std::process::id());
    for line in mine.lines() {
        let mut f = line.splitn(3, ':');
        let (Some(_), Some(kinds), Some(path)) = (f.next(), f.next(), f.next()) else { continue };
        let path = path.trim_start_matches('/');
        let bases = match kinds {
            "" => vec![sys.join(path), sys.join("unified").join(path)],
            k if k.split(',').any(|c| c == "pids") => vec![sys.join("pids").join(path)],
            _ => continue,
        };
        for base in bases {
            let dir = base.join(&name);
            if fs::create_dir(&dir).is_err() {
                continue;
            }
            // Opened, never made: only a pids cgroup has the file.
            let max = fs::OpenOptions::new().write(true).open(dir.join("pids.max"));
            if max.and_then(|mut f| f.write_all(MAX_TASKS.to_string().as_bytes())).is_ok() {
                return Ok(Group(dir));
            }
            let _ = fs::remove_dir(&dir);
        }
    }
    Err(io::Error::other(
        "the forge runs as root, which RLIMIT_NPROC does not cap, and no pids cgroup \
         could be made for the box: run the forge as an ordinary user",
    ))
}

impl Group {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

/// The command a box starts from: setsid, run from inside `group` when there is one.
pub(super) fn command(group: Option<&Group>) -> Command {
    let Some(g) = group else { return Command::new("setsid") };
    let mut c = Command::new("sh");
    c.args(["-c", JOIN, "join"]).arg(g.0.join("cgroup.procs")).arg("setsid");
    c
}

impl Drop for Group {
    /// The pid namespace has ended every task of the box; the group is
    /// removed once the kernel has let the last of them go.
    fn drop(&mut self) {
        for _ in 0..50 {
            if fs::remove_dir(&self.0).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}
