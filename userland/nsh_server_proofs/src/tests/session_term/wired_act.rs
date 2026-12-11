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

//! The events of the session reach the shell, and what the client was sent.

use super::super::session_shell::Bare;
use super::wired::Wired;
use nsh_client::Event as C;
use nsh_server::Event as S;
use nsh_wire::Signal;

impl Wired {
    /// Act on every server event not yet acted on, as nsh.front does.
    pub(super) fn act(&mut self) {
        while self.seen < self.run.s_events.len() {
            let e = self.run.s_events[self.seen].clone();
            self.seen += 1;
            let mut steps = Vec::new();
            let now = self.run.now;
            match e {
                S::Input(b) => self.term.input(&b, now, &mut Bare, &mut steps),
                S::Window { cols, rows } => self.term.window(cols, rows, &mut steps),
                S::Signal(Signal::Interrupt) => self.term.interrupt(now, &mut Bare, &mut steps),
                _ => {}
            }
            self.send(steps);
        }
    }

    /// Keys, as the paced client sends them: on one tick, then the next
    /// `KEEPALIVE` on the next tick, whose answer carries the held echo.
    pub(super) fn keys(&mut self, bytes: &[u8]) {
        self.run.user(|c| c.input(bytes)).expect("input");
        self.act();
        self.tick();
    }

    /// One tick of the client with no keys: a `KEEPALIVE`.
    pub(super) fn tick(&mut self) {
        if self.run.user(|c| c.keepalive()).is_ok() {
            self.act();
        }
    }

    /// Everything the client was sent to draw.
    pub(super) fn drawn(&self) -> Vec<u8> {
        self.run
            .c_events
            .iter()
            .filter_map(|e| match e {
                C::Output(b) => Some(b.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    }
}
