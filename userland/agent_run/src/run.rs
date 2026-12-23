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

//! One run: the sealed test approved, then tries until it passes, the tries
//! run out, or the person stops it. Each try asks the model for the target
//! file, writes it in the folder, and runs the sealed test in the box.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use nonos_eventlog::{LogHeader, Outcome};

use crate::log::Log;
use crate::ports::{Engine, Folder, TestBox};
use crate::sealed::Sealed;
use crate::{prompt, reply};

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    Shipped { path: String, digest: [u8; 32] },
    NotShipped(String),
}

/// What a call left the run doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The sealed test waits for the person's yes or no.
    Waiting,
    /// A try failed and another is left: call `step` again.
    Again,
    Ended(Ended),
}

const MAX_NEW: u32 = 1024;

pub struct Run {
    pub goal: String,
    pub target: String,
    pub sealed: Sealed,
    pub tries_left: u8,
    pub log: Log,
    approved: bool,
    last: Option<String>,
    ended: Option<Ended>,
}

impl Run {
    /// A run for `goal`: `target` is the one file the agent may write.
    pub fn new(
        goal: &str,
        target: &str,
        sealed: Sealed,
        tries: u8,
        header: LogHeader,
        t: u64,
    ) -> Run {
        let mut log = Log::new(header);
        log.sealed(t, sealed.digest, &sealed.path);
        let (goal, target) = (goal.to_string(), reply_target(target));
        Run {
            goal,
            target,
            sealed,
            tries_left: tries,
            log,
            approved: false,
            last: None,
            ended: None,
        }
    }

    /// The person's answer on the sealed test.
    pub fn approve(&mut self, t: u64, yes: bool) -> Step {
        if self.ended.is_some() || self.approved {
            return self.now();
        }
        self.log.approval(t, yes, self.sealed.digest, &self.sealed.path);
        if !yes {
            return self.end(t, Outcome::Refused, "the person refused the sealed test");
        }
        self.approved = true;
        let title = format!("{} ({})", self.goal, self.target);
        self.log.open(t, &title);
        Step::Again
    }

    /// The person stops the run; the folder keeps what was written.
    pub fn halt(&mut self, t: u64) -> Step {
        if self.ended.is_some() {
            return self.now();
        }
        self.end(t, Outcome::Abandoned, "stopped by the person")
    }

    /// One try.
    pub fn step(
        &mut self,
        engine: &mut dyn Engine,
        folder: &mut dyn Folder,
        tbox: &mut dyn TestBox,
        t: u64,
    ) -> Step {
        if self.ended.is_some() || !self.approved {
            return self.now();
        }
        let ask = prompt::ask(&self.goal, &self.target, &self.sealed, self.last.as_deref());
        let answer = match engine.ask(&ask, MAX_NEW) {
            Ok(a) => a,
            Err(why) => {
                return self.end(t, Outcome::Failed, &format!("the model did not answer: {why}"))
            }
        };
        let Some((path, text)) = reply::file(&answer, &self.target) else {
            return self.again(t, String::from("the answer held no file in a ``` block"));
        };
        if self.sealed.is(&path) {
            return self.end(t, Outcome::Refused, "the agent asked to write the sealed test");
        }
        if !reply::inside(&path) || crate::sealed::normal(&path) != self.target {
            return self.end(
                t,
                Outcome::Refused,
                &format!("the agent asked to write {path}, not {}", self.target),
            );
        }
        if let Err(why) = folder.write(&self.target, text.as_bytes()) {
            return self.end(t, Outcome::Failed, &format!("the folder refused the write: {why}"));
        }
        self.log.edit(t, &self.target, text.len() as u64);
        let files: Vec<(String, Vec<u8>)> =
            alloc::vec![(self.target.clone(), text.clone().into_bytes())];
        // A box that ends early costs this try, not the run: a small model
        // often writes a loop that never returns, and the next try is told.
        let v = match tbox.run(&files) {
            Ok(v) => v,
            Err(end) => {
                self.log.box_ended(t, &end);
                return self.again(t, format!("the sealed test did not finish: {}", end.why));
            }
        };
        self.log.tested(t, &v, &self.sealed.path);
        if v.sealed_digest != self.sealed.digest {
            return self.end(
                t,
                Outcome::Refused,
                "the sealed test the box ran is not the one approved",
            );
        }
        if v.failed == 0 && v.passed > 0 {
            let digest = nonos_hash::sha256(text.as_bytes());
            self.log.close(t, Outcome::Done);
            self.log.done(t, true, digest, &self.target);
            let ended = Ended::Shipped { path: self.target.clone(), digest };
            self.ended = Some(ended.clone());
            return Step::Ended(ended);
        }
        self.again(t, v.said)
    }

    fn again(&mut self, t: u64, said: String) -> Step {
        self.tries_left = self.tries_left.saturating_sub(1);
        if self.tries_left == 0 {
            return self.end(t, Outcome::Failed, "the sealed test still fails and no try is left");
        }
        self.last = Some(said);
        Step::Again
    }

    fn end(&mut self, t: u64, outcome: Outcome, why: &str) -> Step {
        if self.approved {
            self.log.close(t, outcome);
        }
        self.log.done(t, false, [0; 32], &format!("not shipped: {why}"));
        let ended = Ended::NotShipped(why.to_string());
        self.ended = Some(ended.clone());
        Step::Ended(ended)
    }

    fn now(&self) -> Step {
        match &self.ended {
            Some(e) => Step::Ended(e.clone()),
            None if self.approved => Step::Again,
            None => Step::Waiting,
        }
    }
}

fn reply_target(target: &str) -> String {
    crate::sealed::normal(target)
}
