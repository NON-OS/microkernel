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

//! A box holds at most MAX_TASKS processes and threads, whoever runs the
//! forge: a fork bomb in a task stops at the cap and leaves the machine its
//! process table. The bomb here is bounded, so without the cap it ends by
//! itself after it has started more than the cap allows.

use std::fs;
use std::time::Duration;

use agent_forge::jail::{run, Boxed, MAX_TASKS};

use crate::scratch::Scratch;

/// Forks until the kernel refuses or `MAX_TASKS + 200` are up; each child
/// becomes a small sleep at once, so the parent holds no memory per child.
const BOMB: &str = "import os, sys\nn = 0\nfor _ in range(int(sys.argv[1])):\n    \
try:\n        p = os.fork()\n    except OSError as e:\n        \
print('refused after', n, e.strerror)\n        break\n    \
if p == 0:\n        os.execv('/bin/sleep', ['sleep', '60'])\n    n += 1\n\
print('started', n)\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_fork_bomb_in_the_box_stops_at_the_cap() {
    let s = Scratch::new("box-tasks");
    let wt = s.path().join("wt");
    let stage = s.path().join("stage");
    [wt.join("src"), stage.clone()].iter().for_each(|d| {
        fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    });
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools: &[] };
    let tries = (MAX_TASKS + 200).to_string();
    let ran = run(&b, &["python3", "-c", BOMB, &tries], Duration::from_secs(120))
        .unwrap_or_else(|e| panic!("box: {e}"));
    let started = ran
        .output
        .lines()
        .find_map(|l| l.strip_prefix("started "))
        .and_then(|n| n.trim().parse::<u32>().ok())
        .unwrap_or_else(|| panic!("no count: {}", ran.output));
    assert!(ran.output.contains("refused after"), "{}", ran.output);
    assert!(started < MAX_TASKS, "{started} started: {}", ran.output);
}

#[test]
fn a_root_forge_with_no_pids_cgroup_runs_no_box() {
    let s = Scratch::new("box-nogroup");
    let sys = s.path();
    fs::create_dir_all(sys.join("pids/forge")).unwrap_or_else(|e| panic!("{e}"));
    let mine = "4:memory:/forge\n8:pids:/forge\n0::/forge\n";
    let refused = agent_forge::jail::make(sys, mine).err().map(|e| e.to_string());
    assert!(refused.is_some_and(|e| e.contains("run the forge as an ordinary user")));
    let left = fs::read_dir(sys.join("pids/forge")).map(|d| d.count()).unwrap_or(usize::MAX);
    assert_eq!(left, 0, "the folder it tried is taken away again");
}
