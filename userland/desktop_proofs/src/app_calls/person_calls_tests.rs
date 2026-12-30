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

//! No program a person waits on makes a call that waits for ever: the
//! desktop shell, login, the file manager, the terminal, the store, the
//! wallet, SimpleX, the installer, setup, and every app built on
//! app_skeleton. Each `ipc_call` in their source gives a bound; a wait of 0
//! is for ever, and one answer lost or never sent held the screen where it
//! stood. Servers waiting for requests receive, they do not call, and are
//! not read here.

use std::path::{Path, PathBuf};

const PROGRAMS: [&str; 12] = [
    "capsule_desktop_shell/src",
    "capsule_login/src",
    "capsule_file_manager/src",
    "capsule_terminal/src",
    "capsule_app_store/src",
    "capsule_wallet_nonos/src",
    "capsule_simplex_ui/src",
    "capsule_installer/src",
    "capsule_setup_wizard/src",
    "app_skeleton/src",
    "capsule_image_viewer/src",
    "capsule_linux/src",
];

fn userland() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// The arguments of the call whose `(` is at `open`, split at top-level
/// commas.
fn arguments(text: &str, open: usize) -> Option<Vec<String>> {
    let (mut depth, mut cur, mut args) = (0usize, String::new(), Vec::new());
    for c in text[open..].chars() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                if depth == 1 {
                    continue;
                }
            }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    // A trailing comma leaves nothing after it.
                    if !cur.trim().is_empty() {
                        args.push(cur.trim().to_string());
                    }
                    return Some(args);
                }
            }
            ',' if depth == 1 => {
                args.push(core::mem::take(&mut cur).trim().to_string());
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    None
}

/// Each call in `text` to `ipc_call` whose wait is 0, by line.
fn for_ever(text: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    for (at, _) in text.match_indices("ipc_call(") {
        let before = &text[..at];
        if before.ends_with("fn ") || before.ends_with("mk_") || before.ends_with('_') {
            continue;
        }
        let Some(args) = arguments(text, at + "ipc_call".len()) else { continue };
        if args.len() == 4 && args[3] == "0" {
            lines.push(before.matches('\n').count() + 1);
        }
    }
    lines
}

#[test]
fn no_program_a_person_waits_on_calls_with_a_wait_of_zero() {
    let mut found = Vec::new();
    for program in PROGRAMS {
        let mut files = Vec::new();
        sources(&userland().join(program), &mut files);
        assert!(!files.is_empty(), "{program}");
        for file in files {
            let text = std::fs::read_to_string(&file).expect("source");
            for line in for_ever(&text) {
                found.push(format!("{}:{line}", file.display()));
            }
        }
    }
    assert!(found.is_empty(), "calls that wait for ever: {found:#?}");
}

#[test]
fn the_reading_finds_a_wait_of_zero_however_the_call_is_laid_out() {
    assert_eq!(for_ever("let rc = ipc_call(port as u64, &tx, &mut rx[..], 0);"), [1]);
    assert_eq!(for_ever("x\nipc_call(\n    p,\n    &req,\n    &mut resp[..],\n    0,\n)"), [2]);
    assert_eq!(for_ever("ipc_call(p, &f(a, 0), &mut r, WAIT_MS)"), Vec::<usize>::new());
    assert_eq!(
        for_ever("pub fn ipc_call(e: u64, q: &[u8], r: &mut [u8], t: u64) -> i64 {"),
        Vec::<usize>::new()
    );
}

#[test]
fn the_bounds_login_setup_and_ping_give() {
    let read = |p: &str| std::fs::read_to_string(userland().join(p)).expect(p);
    let login = read("capsule_login/src/clients/wait.rs");
    assert!(login.contains("pub const CALL_WAIT_MS: u64 = 5_000;"));
    assert!(login.contains("pub const KEYRING_WAIT_MS: u64 = 60_000;"));
    assert!(read("capsule_setup_wizard/src/clients/wait.rs")
        .contains("pub const CALL_WAIT_MS: u64 = 5_000;"));
    let ping = read("capsule_terminal/src/command/builtin/ping/mod.rs");
    assert!(ping.contains("const CALL_WAIT_MS: u64 = DEADLINE_MS as u64;"));
}

/// A decode and a call to net.anon may take long, so they wait generously,
/// and one with no answer in time says so where the person looks: the
/// viewer's status line, the Linux program's terminal.
#[test]
fn the_viewer_and_the_linux_programs_wait_long_and_say_when_it_ran_out() {
    let read = |p: &str| std::fs::read_to_string(userland().join(p)).expect(p);
    let decode = read("capsule_image_viewer/src/viewer/decode.rs");
    assert!(decode.contains("pub const DECODE_WAIT_MS: u64 = 30_000;"));
    assert!(decode.contains("    if rc == E_TIMEDOUT {\n        return Err(NO_ANSWER);\n    }"));
    let says = read("capsule_image_viewer/src/viewer/says.rs");
    assert!(says.contains("\"codec no answer\" => \"the image decoder did not answer in 30 s\","));
    let anon = read("capsule_linux/src/linux/net/anon_wait.rs");
    assert!(anon.contains("pub const ANON_WAIT_MS: u64 = 30_000;"));
    assert!(anon.contains("crate::linux::console::say(NO_ANSWER);"));
    assert!(anon.contains("    if SAID.swap(true, Ordering::Relaxed) {\n        return;\n    }"));
    for at in
        ["capsule_linux/src/linux/net/anon_call.rs", "capsule_linux/src/linux/net/grant/ask.rs"]
    {
        assert!(read(at).contains("heard(n);"), "{at} says a call with no answer");
    }
}
