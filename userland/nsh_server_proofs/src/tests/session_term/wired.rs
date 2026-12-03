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

//! A session with the shell admitted, as nsh.front holds one.

use crate::kit::run::Run;
use nonos_shell::session::Who;
use nonos_shell::term::{Step, TermShell};
use nsh_server::Event as S;

/// A session with the shell admitted, and how many server events it has
/// acted on.
pub(super) struct Wired {
    pub(super) run: Run,
    pub(super) term: TermShell,
    pub(super) seen: usize,
}

impl Wired {
    pub(super) fn new() -> Self {
        let run = Run::logged_in();
        let a = run
            .s_events
            .iter()
            .find_map(|e| match e {
                S::Admit(a) => Some(a.clone()),
                _ => None,
            })
            .expect("admitted");
        let mut term = TermShell::new();
        let who = Who {
            user: a.user.clone(),
            role: a.role.clone(),
            subject: a.subject,
            caps: a.caps.names(),
        };
        let mut steps = Vec::new();
        term.admit(who, b"nsh: test\r\n", run.now, &mut steps);
        let seen = run.s_events.len();
        let mut w = Wired { run, term, seen };
        w.send(steps);
        w
    }

    pub(super) fn send(&mut self, steps: Vec<Step>) {
        for step in steps {
            match step {
                Step::Command(l) => {
                    self.run.host(|s, now, r| s.command(&l, now, r)).expect("command")
                }
                Step::Output(b) => self.run.host(|s, now, r| s.output(&b, now, r)).expect("output"),
                Step::Exit(c) => self.run.host(|s, now, r| s.exit(c, now, r)).expect("exit"),
            }
        }
    }
}
