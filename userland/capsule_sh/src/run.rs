// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A script run a line at a time by the headless session: its exit status
//! is `exit`, or else those of the last command, as a shell is.

use nonos_shell::host::Host;
use nonos_shell::out::ShellOut;
use nonos_shell::session::{Flow, Session};

/// Run one line; Some(status) when it ran `exit`.
pub fn line(
    s: &mut Session,
    text: &[u8],
    out: &mut dyn ShellOut,
    host: &mut dyn Host,
) -> Option<i32> {
    if text.iter().all(u8::is_ascii_whitespace) {
        return None;
    }
    match s.run_line(text, out, host) {
        Flow::Exit(code) => Some(code),
        Flow::Next => None,
    }
}

/// Run every line of `script` in one session; the status it ends with.
pub fn script(script: &[u8], out: &mut dyn ShellOut, host: &mut dyn Host) -> i32 {
    let mut s = Session::default();
    for text in script.split(|c| *c == b'\n') {
        if let Some(code) = line(&mut s, text, out, host) {
            return code;
        }
    }
    s.last_status
}
