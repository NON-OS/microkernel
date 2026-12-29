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

//! What the person sees in the Terminal: plain lines, each led by who works
//! (planner, coder, tester, reviewer, run), the words of the model as they
//! come, and each test, diff and test output whole under its title. With two
//! tasks the worker is named with its task, `coder 2`, and a stream of words
//! that changes hands starts on a line of its own.

use std::io::Write;

use agent_run::{Role, Show};

/// Prints to `out`, flushing after each piece so it shows as it comes.
pub struct Printer<W: Write> {
    pub out: W,
    /// Who the words being printed are from, while a stream is open.
    open: Option<String>,
}

impl<W: Write> Printer<W> {
    pub fn new(out: W) -> Self {
        Printer { out, open: None }
    }

    fn close(&mut self) {
        if self.open.take().is_some() {
            let _ = self.out.write_all(b"\n");
        }
    }

    /// One line from `who`.
    pub fn line(&mut self, who: &str, text: &str) {
        self.close();
        let _ = writeln!(self.out, "{who}: {text}");
        let _ = self.out.flush();
    }

    /// A piece of the words of the model, from `who`.
    pub fn words(&mut self, who: &str, piece: &str) {
        if self.open.as_deref() != Some(who) {
            self.close();
            let _ = writeln!(self.out, "{who} writes:");
            self.open = Some(who.to_string());
        }
        let _ = self.out.write_all(piece.as_bytes());
        let _ = self.out.flush();
    }

    /// A whole text from `who` under `title`, each line indented.
    pub fn block(&mut self, who: &str, title: &str, body: &str) {
        self.close();
        let _ = writeln!(self.out, "{who}: {title}");
        for l in body.lines() {
            let _ = writeln!(self.out, "    {l}");
        }
        if body.is_empty() {
            let _ = writeln!(self.out, "    (nothing)");
        }
        let _ = self.out.flush();
    }

    /// Ends an open stream of words, at the end of the run.
    pub fn end(&mut self) {
        self.close();
        let _ = self.out.flush();
    }
}

/// The printer as the Show of one task: `task` 0 when the goal has one, else
/// its number, which goes after the name of each worker.
pub struct Task<'a, W: Write> {
    pub to: &'a mut Printer<W>,
    pub task: usize,
}

impl<W: Write> Task<'_, W> {
    pub fn who(&self, role: Role) -> String {
        match self.task {
            0 => role.name().to_string(),
            n => format!("{} {n}", role.name()),
        }
    }
}

impl<W: Write> Show for Task<'_, W> {
    fn line(&mut self, who: Role, text: &str) {
        let w = self.who(who);
        self.to.line(&w, text);
    }
    fn words(&mut self, who: Role, piece: &str) {
        let w = self.who(who);
        self.to.words(&w, piece);
    }
    fn block(&mut self, who: Role, title: &str, body: &str) {
        let w = self.who(who);
        self.to.block(&w, title, body);
    }
}
