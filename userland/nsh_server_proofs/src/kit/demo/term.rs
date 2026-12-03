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

//! The NONOS shell behind the demo host, in place of `/bin/sh`: the line
//! editor and the shared session (`nonos_shell::term`), wired to the server
//! exactly as nsh.front wires them. The session's machine is the proofs'
//! scripted host, which answers the clocks and randomness and refuses the
//! rest, so what runs is the shell's own language and builtins.

use super::served::send;
use super::shell::Host;
use super::{urandom, Clock};
use nonos_shell::session::Who;
use nonos_shell::term::{Step, TermShell};
use nonos_shell_proofs::kit::Script;
use nsh_server::Event as S;
use nsh_wire::Signal;
use std::time::{SystemTime, UNIX_EPOCH};

const BANNER: &[u8] = b"nsh: NONOS shell on the development host (nshd)\r\n";

fn machine() -> Script {
    let wall = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).ok();
    Script { random: Some(0x5a), wall_ms: wall, uptime_ms: Some(1_000), ..Script::default() }
}

#[derive(Default)]
pub struct Behind(TermShell);

impl Behind {
    pub fn act(&mut self, s: &mut Host, e: &S, clock: &Clock) {
        let now = clock.now();
        let mut steps = Vec::new();
        match e {
            S::Admit(a) => {
                s.begin(a.caps, now, &mut urandom).expect("begin");
                let who = Who {
                    user: a.user.clone(),
                    role: a.role.clone(),
                    subject: a.subject,
                    caps: a.caps.names(),
                };
                self.0.admit(who, BANNER, now, &mut steps);
            }
            S::Input(bytes) => self.0.input(bytes, now, &mut machine(), &mut steps),
            S::Window { cols, rows } => self.0.window(*cols, *rows, &mut steps),
            S::Signal(Signal::Interrupt) => self.0.interrupt(now, &mut machine(), &mut steps),
            S::Signal(Signal::End) | S::Stop(_) => steps.push(Step::Exit(0)),
            _ => {}
        }
        send(s, steps, clock);
    }

    pub fn tick(&mut self, s: &mut Host, clock: &Clock) {
        let mut steps = Vec::new();
        self.0.tick(clock.now(), &mut machine(), &mut steps);
        send(s, steps, clock);
    }
}
