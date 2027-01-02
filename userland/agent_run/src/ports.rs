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

//! What the loop asks of the system, and nothing more.

use alloc::string::String;
use alloc::vec::Vec;

/// The words of the model for one ask, or why there are none.
pub type Answer = Result<String, &'static str>;

/// The model: engine.tide on NONOS, a stand-in on the host.
pub trait Engine {
    /// The model's answer to `prompt`, at most `max_new` tokens.
    fn ask(&mut self, prompt: &str, max_new: u32) -> Answer;

    /// `ask`, with each piece of the answer handed to `piece` as the model
    /// writes it. An engine that cannot stream hands the whole answer once.
    fn ask_shown(&mut self, prompt: &str, max_new: u32, piece: &mut dyn FnMut(&str)) -> Answer {
        let answer = self.ask(prompt, max_new);
        if let Ok(text) = &answer {
            piece(text);
        }
        answer
    }
}

/// The one folder of the run. `write` takes a path relative to it.
pub trait Folder {
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), &'static str>;
}

/// How a run of the sealed test in the box ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub passed: u32,
    pub failed: u32,
    pub duration_ms: u32,
    /// The last lines the test printed, for the next ask and the log.
    pub said: String,
    /// The digest of the sealed test as the box ran it.
    pub sealed_digest: [u8; 32],
}

/// A box that ended before the sealed test did: it never started, it was
/// killed at its time limit, or it died. `exit` is its status, as the box's
/// `[BOX]` report gives it; `-9` for a kill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxEnd {
    pub why: &'static str,
    pub started: bool,
    pub exit: i32,
}

/// The box that runs the sealed test against the files written so far.
pub trait TestBox {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd>;

    /// Runs the test file `test` (path, text) against the files, in a box
    /// of its own, as the sealed test is run: the check of an objection of
    /// the reviewer (objection.rs). A box that cannot says so, and the
    /// objection it could not check stands.
    fn check(
        &mut self,
        files: &[(String, Vec<u8>)],
        test: (&str, &str),
    ) -> Result<Verdict, BoxEnd> {
        let _ = (files, test);
        Err(BoxEnd { why: "this box runs no check", started: false, exit: 0 })
    }
}
