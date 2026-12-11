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

//! The shell behind the sealed session: the shared NONOS shell behind a
//! terminal (`nonos_shell::term`), the same line editor and command language
//! the terminal runs, as the admitted login, which `whoami` prints. The
//! the terminal of the client is in raw mode, so every key arrives here; the editor
//! echoes and draws them, and `WINDOW` frames size it. Each command is
//! recorded with `command` before its output, as nsh/1 requires; the record
//! goes to the client at the end of the session, and nsh.front keeps no copy,
//! since it holds no filesystem capability. An escalation is refused, since
//! no second session launcher exists in the guest yet.

use crate::session::Host;
use crate::shell_host::FrontHost;
use crate::{clock, refused_said, rng};
use alloc::vec::Vec;
use nonos_libc::slice::bytes::debug_line;
use nonos_shell::session::Who;
use nonos_shell::term::{Step, TermShell};
use nsh_server::Event as S;
use nsh_wire::Signal;

const BANNER: &[u8] = b"nsh: NONOS attested shell (development); help lists the commands\r\n";

/// One shell for one session, fed the terminal events of the session.
pub struct Shell {
    term: TermShell,
}

impl Shell {
    pub fn new() -> Self {
        Shell { term: TermShell::new() }
    }

    /// Act on one server event.
    pub fn act(&mut self, s: &mut Host, e: &S) {
        let now = clock::now();
        let mut steps = Vec::new();
        match e {
            S::Admit(a) => {
                let _ = s.begin(a.caps, now, &mut rng::fill);
                let who = Who {
                    user: a.user.clone(),
                    role: a.role.clone(),
                    subject: a.subject,
                    caps: a.caps.names(),
                };
                self.term.admit(who, BANNER, now, &mut steps);
            }
            S::Input(bytes) => self.term.input(bytes, now, &mut FrontHost, &mut steps),
            S::Window { cols, rows } => self.term.window(*cols, *rows, &mut steps),
            S::Signal(Signal::Interrupt) => self.term.interrupt(now, &mut FrontHost, &mut steps),
            S::Signal(Signal::End) | S::Stop(_) => {
                let _ = s.exit(0, now, &mut rng::fill);
            }
            S::Escalate { .. } => {
                let _ = s.escalation_failed(now, &mut rng::fill);
            }
            S::Refused(why) => {
                let text = refused_said::line(why);
                let _ = debug_line(text.as_ref());
            }
            _ => {}
        }
        send(s, steps);
    }

    /// Let time pass: a lone Escape key, and the answer of the terminal to the
    /// encoding probe when it never comes.
    pub fn tick(&mut self, s: &mut Host) {
        let mut steps = Vec::new();
        self.term.tick(clock::now(), &mut FrontHost, &mut steps);
        send(s, steps);
    }
}

/// Hand the steps of the shell to the server in order.
fn send(s: &mut Host, steps: Vec<Step>) {
    let mut rand = rng::fill;
    for step in steps {
        let _ = match step {
            Step::Command(line) => s.command(&line, clock::now(), &mut rand),
            Step::Output(bytes) => s.output(&bytes, clock::now(), &mut rand),
            Step::Exit(code) => s.exit(code, clock::now(), &mut rand),
        };
    }
}
