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

//! A box has no terminal: run from a shell, the forge controlling
//! terminal does not follow its program into the box, and the box holds no
//! /dev/tty, so nothing in it can type into the shell (TIOCSTI). The test
//! runs itself again under `script`, which gives it a terminal of its own.

use std::fs;
use std::process::Command;
use std::time::Duration;

use agent_forge::jail::{run, Boxed};

use crate::scratch::Scratch;

/// Set in the copy of this test `script` runs: the folder to work in.
const CHILD: &str = "NONOS_BOX_TTY_CHILD";

/// The device number of the controlling terminal in a /proc/<pid>/stat line; 0
/// for none.
const TTY_NR: &str = "open('/proc/self/stat').read().rsplit(')', 1)[1].split()[4]";

fn tty_nr() -> String {
    let stat = fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let after = stat.rsplit_once(')').map(|(_, a)| a).unwrap_or_default();
    after.split_whitespace().nth(4).unwrap_or("none").to_string()
}

/// What the copy under `script` does: says its own terminal, then runs the
/// box and says those of the box, and whether TIOCSTI on /dev/tty went through.
#[test]
fn tty_child() {
    let Some(dir) = std::env::var_os(CHILD) else { return };
    let dir = std::path::PathBuf::from(dir);
    let (wt, stage) = (dir.join("wt"), dir.join("stage"));
    [wt.join("src"), stage.clone()].iter().for_each(|d| {
        fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    });
    println!("outside {}", tty_nr());
    let probe = format!(
        "import fcntl, termios\nprint('inside', {TTY_NR})\ntry:\n    f = open('/dev/tty', 'wb')\n    \
fcntl.ioctl(f, termios.TIOCSTI, b'#')\n    print('typed')\nexcept OSError as e:\n    print('held', e.errno)\n"
    );
    let writes = ["src".to_string()];
    let b = Boxed { stage: &stage, worktree: &wt, writes: &writes, added: None, tools: &[] };
    let ran = run(&b, &["python3", "-c", &probe], Duration::from_secs(20))
        .unwrap_or_else(|e| panic!("unshare: {e}"));
    println!("{}", ran.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_box_has_no_terminal_to_type_into() {
    let s = Scratch::new("box-tty");
    let exe = std::env::current_exe().unwrap_or_else(|e| panic!("{e}"));
    let line = format!(
        "{} --exact tests::box_tty_tests::tty_child --nocapture --test-threads 1",
        exe.display()
    );
    let out = Command::new("script")
        .args(["-qec", &line, "/dev/null"])
        .env(CHILD, s.path())
        .output()
        .unwrap_or_else(|e| panic!("script: {e}"));
    let text = String::from_utf8_lossy(&out.stdout).replace('\r', "");
    let said = |word: &str| {
        text.lines().find_map(|l| l.split_once(word).map(|(_, v)| v.trim().to_string()))
    };
    let outside = said("outside ").unwrap_or_else(|| panic!("{text}"));
    assert_ne!(outside, "0", "the copy under script has a terminal: {text}");
    assert_eq!(said("inside ").as_deref(), Some("0"), "the box has none: {text}");
    assert!(!text.contains("typed"), "{text}");
    // No /dev/tty to open, and a /dev it cannot write one into.
    assert!(said("held ").is_some(), "{text}");
}
