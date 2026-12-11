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

//! What a program in the box of a task can reach: its worktree at /tmp/wt,
//! writable only in the folders of the task, the programs of the system read-only, and
//! nothing else: no home, no other folder of the run, no network, no other
//! process. A program that runs out of time is ended.

use std::fs;
use std::time::Duration;

use agent_forge::jail::{run, Boxed, Ran};

use crate::scratch::Scratch;

fn in_box(scratch: &Scratch, script: &str, limit: Duration) -> Ran {
    let wt = scratch.path().join("wt");
    let stage = scratch.path().join("stage");
    [wt.join("src"), wt.join("tests/sealed"), stage.clone()].iter().for_each(|d| {
        fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    });
    fs::write(wt.join("tests/sealed/test.sh"), "true\n").unwrap_or_else(|e| panic!("{e}"));
    let writes = ["src".to_string()];
    let b = Boxed { stage: &stage, worktree: &wt, writes: &writes, added: None };
    run(&b, &["sh", "-c", script], limit).unwrap_or_else(|e| panic!("unshare: {e}"))
}

#[test]
fn the_task_writes_its_folders_and_nothing_else() {
    let s = Scratch::new("box-writes");
    let ran = in_box(
        &s,
        "pwd; echo made > src/made && echo x > tests/sealed/test.sh",
        Duration::from_secs(20),
    );
    assert!(!ran.passed(), "{}", ran.output);
    assert!(
        ran.output.contains("/tmp/wt") && ran.output.contains("Read-only file system"),
        "{}",
        ran.output
    );
    assert_eq!(fs::read_to_string(s.path().join("wt/src/made")).ok().as_deref(), Some("made\n"));
    assert_eq!(
        fs::read_to_string(s.path().join("wt/tests/sealed/test.sh")).ok().as_deref(),
        Some("true\n")
    );
}

#[test]
fn the_box_holds_the_worktree_alone() {
    let s = Scratch::new("box-alone");
    let host = s.path().display().to_string();
    let script = format!(
        "test ! -e /home && test ! -e /root && test ! -e '{host}' && test ! -e /tmp/wt/../stage \
         && ls /tmp && echo x > /usr/forge-x"
    );
    let ran = in_box(&s, &script, Duration::from_secs(20));
    assert!(ran.output.trim_start().starts_with("added\nwt\n"), "{}", ran.output);
    assert!(ran.output.contains("Read-only file system"), "{}", ran.output);
}

#[test]
fn the_box_has_no_network_and_no_other_process() {
    let s = Scratch::new("box-net");
    let ran = in_box(&s, "cat /proc/net/dev; ls /proc | grep -c '^[0-9]'", Duration::from_secs(20));
    assert!(ran.passed(), "{}", ran.output);
    let ifaces: Vec<&str> =
        ran.output.lines().filter_map(|l| l.split_once(':').map(|(i, _)| i.trim())).collect();
    assert_eq!(ifaces, ["lo"], "{}", ran.output);
    let procs: u32 = ran.output.lines().last().and_then(|l| l.trim().parse().ok()).unwrap_or(99);
    assert!(procs <= 4, "{procs} processes: {}", ran.output);
}

#[test]
fn a_program_past_its_time_is_ended() {
    let s = Scratch::new("box-time");
    let ran = in_box(&s, "sleep 30 & sleep 30", Duration::from_millis(500));
    assert!(ran.timed_out && ran.status.is_none());
}
