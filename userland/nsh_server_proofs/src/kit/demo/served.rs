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

//! What serves a demo session, `/bin/sh` (`shell`) or the NONOS shell
//! (`term::Behind`), and the record kept as it grows when a store keeps one.

use super::shell::{act, Host};
use super::term::Behind;
use super::{urandom, Clock};
use nonos_shell::term::Step;
use nsh_record_store::Keeper;
use nsh_server::Event as S;

pub enum Served {
    /// `/bin/sh`, and the input not yet ended by a line end.
    Sh(Vec<u8>),
    /// Boxed: the editor state of the shell is over a kilobyte, and a `/bin/sh`
    /// session should not carry that much unused.
    Nonos(Box<Behind>),
}

impl Served {
    pub fn new(nonos: bool) -> Self {
        if nonos {
            Served::Nonos(Box::default())
        } else {
            Served::Sh(Vec::new())
        }
    }

    /// Act on one server event.
    pub fn act(&mut self, s: &mut Host, e: &S, clock: &Clock) {
        match self {
            Served::Sh(line) => act(s, e, line, clock),
            Served::Nonos(b) => b.act(s, e, clock),
        }
    }

    /// Let time pass: the editor of the NONOS shell waits on it, `/bin/sh` does not.
    pub fn tick(&mut self, s: &mut Host, clock: &Clock) {
        if let Served::Nonos(b) = self {
            b.tick(s, clock);
        }
    }
}

/// Hand the steps of the NONOS shell to the server in order.
pub fn send(s: &mut Host, steps: Vec<Step>, clock: &Clock) {
    for step in steps {
        match step {
            Step::Command(l) => s.command(&l, clock.now(), &mut urandom).expect("command"),
            Step::Output(b) => s.output(&b, clock.now(), &mut urandom).expect("output"),
            Step::Exit(c) => s.exit(c, clock.now(), &mut urandom).expect("exit"),
        }
    }
}

/// Keep `e` in the record, when one is kept. False when the store failed:
/// the connection ends, so no command runs unrecorded.
pub fn kept(keeper: &mut Option<Keeper>, e: &S) -> bool {
    let Some(Err(err)) = keeper.as_mut().map(|k| k.keep(e)) else { return true };
    eprintln!("nshd: the record could not be kept: {err}");
    false
}
