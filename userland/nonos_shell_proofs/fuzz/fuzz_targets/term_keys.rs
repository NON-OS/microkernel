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

#![no_main]

//! Any keys, times and window sizes into the shell behind a terminal, as
//! nsh.front runs it: it never panics; nothing follows its `Exit`; every
//! command it records is one line the session reads; and everything it
//! draws reaches a terminal as nothing but the editor's own escapes,
//! command output included, since the session's builtins print text.

use libfuzzer_sys::fuzz_target;
use nonos_shell::session::Who;
use nonos_shell::term::{Step, TermShell};
use nonos_shell_proofs::kit::Script;
use nonos_shell_proofs::screen::Screen;

fuzz_target!(|data: &[u8]| {
    let mut t = TermShell::new();
    let who = Who {
        user: b"fz".to_vec(),
        role: b"operator".to_vec(),
        subject: [0; 64],
        caps: Vec::new(),
    };
    let mut steps = Vec::new();
    t.admit(who, b"", 0, &mut steps);
    let mut screen = Screen::new(80, 24);
    let (mut now, mut i) = (0u64, 0usize);
    while i < data.len() {
        let op = data[i];
        i += 1;
        let n = usize::from(op >> 3) + 1;
        let arg = &data[i..(i + n).min(data.len())];
        match op & 3 {
            0 | 1 => {
                t.input(arg, now, &mut Script::default(), &mut steps);
                i += arg.len();
            }
            2 => {
                now += u64::from(op >> 2) * 20;
                t.tick(now, &mut Script::default(), &mut steps);
            }
            _ => {
                let cols = u16::from(arg.first().copied().unwrap_or(80)).max(1);
                t.window(cols, 24, &mut steps);
                screen.cols = usize::from(cols);
                for l in screen.lines.iter_mut().chain(screen.styles.iter_mut()) {
                    l.resize(screen.cols, String::new());
                }
                screen.col = screen.col.min(screen.cols - 1);
                i += arg.len().min(1);
            }
        }
    }
    if let Some(at) = steps.iter().position(|s| matches!(s, Step::Exit(_))) {
        assert_eq!(at, steps.len() - 1, "nothing after the exit");
    }
    for s in &steps {
        match s {
            Step::Command(line) => {
                let mut quote = None;
                for &b in line {
                    match quote {
                        Some(q) if b == q => quote = None,
                        None if b == b'"' || b == b'\'' => quote = Some(b),
                        None => {
                            assert_ne!(b, b'\n', "a line end outside quotes reached the session")
                        }
                        _ => {}
                    }
                }
            }
            Step::Output(b) => screen.feed(b),
            Step::Exit(_) => {}
        }
    }
    assert!(screen.stray.is_empty(), "{:?}", screen.stray);
});
