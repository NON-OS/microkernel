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

//! What a person can do on the Proofs screens.

use alloc::format;
use alloc::string::String;

use super::{Proofs, View, LIST_HEAD};
use crate::about::data::build::VERSION;
use crate::about::data::proofs::judge::signed::{Signed, PAUSE_MS};
use crate::about::data::proofs::judge::step::Item;
use crate::about::data::proofs::live::{live, Missing};
use crate::about::data::proofs::{
    answer, board, clock, evidence, live_inputs, sample, send, uptime_ms,
};
use crate::about::format::trimmed;
use nonos_boot_check::Slot;

fn version() -> &'static str {
    core::str::from_utf8(trimmed(VERSION)).unwrap_or("")
}

impl Proofs {
    /// One sample of the kernel, judged with the document already held.
    pub fn refresh(&mut self) {
        let facts = sample();
        self.board = Some(board(&facts, &self.signed));
        self.facts = Some(facts);
    }

    /// Takes the answer of the TPM when one is in, takes a fresh sample, and
    /// sends the next question when that is due. Nothing here waits: a worker
    /// asks, and the window draws, scrolls and closes meanwhile.
    pub fn tick(&mut self) {
        if self.asking {
            if let Some(answer) = answer() {
                self.asking = false;
                self.take(answer);
            }
        }
        self.refresh();
        self.ask |= self.due();
        if self.ask && !self.asking && self.rested() && send() {
            (self.ask, self.asking) = (false, true);
        }
    }

    fn take(&mut self, answer: Signed) {
        let soon = matches!(answer, Signed::Checked(_) | Signed::Paced | Signed::Changed);
        self.answered = (self.now().unwrap_or(0), soon);
        let said = match &answer {
            // It came at the wrong moment: the question stands, and the foot
            // goes on saying what it said.
            Signed::Paced | Signed::Changed | Signed::NotAsked => {
                self.ask = true;
                None
            }
            Signed::Checked(_) | Signed::Failed(_) | Signed::Malformed => Some("Checked at"),
            Signed::Refused | Signed::NoChallenge => Some("No document at"),
        };
        // The word before a copy stays until the person answers it.
        if let Some(said) = said.filter(|_| !self.warned) {
            self.note = format!("{said} {}", clock());
        }
        self.signed = core::mem::replace(&mut self.signed, Signed::NotAsked).after(answer);
    }

    fn now(&self) -> Option<u64> {
        self.facts.as_ref().and_then(|f| f.now_ms)
    }

    /// Whether a second passed since the last answer: the TPM signs no more
    /// often than that.
    fn rested(&self) -> bool {
        self.now().is_none_or(|now| now.saturating_sub(self.answered.0) >= PAUSE_MS)
    }

    /// Whether the TPM is to be asked again without a press.
    fn due(&self) -> bool {
        let registry = self.facts.as_ref().and_then(|f| f.registry);
        !self.asking && self.signed.due(registry, self.now(), self.answered)
    }

    /// Everything again: a new sample now and a new document on the tick.
    pub fn check_again(&mut self) {
        self.note = String::from("Checking again");
        (self.ask, self.warned) = (true, false);
    }

    /// Copies the evidence. One that names this machine is copied on the
    /// second press, after the foot has said so.
    pub fn copy(&mut self) {
        let Some(b) = &self.board else { return };
        let names = matches!(self.signed, Signed::Checked(_));
        if names && !self.warned {
            self.warned = true;
            self.note = String::from("It names this machine. C again to copy.");
            return;
        }
        self.warned = false;
        let text = evidence::text(version(), b, &self.signed);
        self.note = String::from(match nonos_app_skeleton::clipboard_copy(text.as_bytes()) {
            Ok(()) => "Copied",
            Err(_) => "Not copied. The clipboard did not take it.",
        });
    }

    /// The text of the on-screen code, or `None` without a kernel to name.
    pub fn code(&self) -> Option<String> {
        evidence::code(version(), self.facts.as_ref()?)
    }

    pub fn show_code(&mut self) {
        self.go(View::Code);
    }

    /// Runs the proofs of this boot through the gates' own check here, on
    /// the bytes the kernel serves, or on copies with one byte changed.
    fn run_live(&mut self, changed: bool) {
        let read = self.facts.as_ref().map_or(Err(Missing::NoRoot(Slot::Kernel)), live_inputs);
        self.live = live(read, changed, &uptime_ms);
        if self.view != View::Live {
            self.go(View::Live);
        }
    }

    pub fn check_yourself(&mut self) {
        self.run_live(false);
    }

    /// On the page of Check it yourself, the same with one byte changed.
    pub fn change_byte(&mut self) {
        if self.view == View::Live {
            self.run_live(true);
        }
    }

    /// Opens the chosen line.
    pub fn open(&mut self) {
        let next = match self.view {
            View::Board => match self.items().get(self.line) {
                Some(Item::Programs) => View::Programs,
                Some(item) => View::Step(*item),
                None => return,
            },
            View::Programs if self.program < LIST_HEAD => View::Step(Item::Programs),
            View::Programs => match self.rows().get(self.program - LIST_HEAD) {
                Some(r) => View::Program(r.pid),
                None => return,
            },
            _ => return,
        };
        self.go(next);
    }

    /// One step out; false on the board, which has nothing outside it.
    pub fn back(&mut self) -> bool {
        let out = match self.view {
            View::Board => return false,
            View::Program(_) | View::Step(Item::Programs) => View::Programs,
            View::Programs | View::Step(_) | View::Code | View::Live => View::Board,
        };
        self.go(out);
        true
    }

    fn go(&mut self, view: View) {
        self.view = view;
        self.scroll = 0;
        self.warned = false;
    }
}
