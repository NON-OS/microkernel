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
//! file, writes it in the folder, and runs the sealed test in the box. A
//! coder that hands back, byte for byte, a file the reviewer rejected has
//! no more to give: the run stops trying and waits for the person, who
//! ships it as it is or not (`decide`). It never ships by itself.
//!
//! When the reviewer names a call the file answers with another value than
//! it expects, of a file the sealed test passed, the run asks the person
//! which value is right (`question`, then `answer`): the file ships when
//! they hold its value right, the coder tries again when they hold the
//! reviewer right, and nothing ships when nobody answers.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use nonos_eventlog::{LogHeader, Outcome};

use crate::lang::Lang;
use crate::log::Log;
use crate::objection::{self, Held, Question};
use crate::ports::{Answer, Engine, Folder, TestBox};
use crate::review::Said;
use crate::sealed::Sealed;
use crate::show::{Role, Show, Unseen};
use crate::{diff, prompt, reply, review};

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    Shipped { path: String, digest: [u8; 32] },
    NotShipped(String),
}

/// A file the sealed test passed and the reviewer rejected, handed back
/// the same by the coder: what the person sees before deciding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objection {
    pub text: String,
    pub why: String,
}

/// Why a run ends whose last try did not pass.
const TEST_FAILS: &str = "the sealed test still fails and no try is left";

/// What a call left the run doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The sealed test waits for the person's yes or no.
    Waiting,
    /// A try failed and another is left: call `step` again.
    Again,
    /// The coder handed back the file the reviewer rejected: the person
    /// decides (`objection`, then `decide`); or the person says which value
    /// of a call is right (`question`, then `answer`).
    Deciding,
    Ended(Ended),
}

const MAX_NEW: u32 = 1024;
/// The reviewer answers in a line.
const REVIEW_NEW: u32 = 128;

pub struct Run {
    pub goal: String,
    pub target: String,
    pub sealed: Sealed,
    pub tries_left: u8,
    pub log: Log,
    approved: bool,
    last: Option<String>,
    ended: Option<Ended>,
    /// A version the sealed test passed goes to the reviewer before it ships.
    review: bool,
    /// The text last written to the target, for the diff of the next.
    written: String,
    tries: u8,
    /// Every file the reviewer rejected, and why: a coder may go back and
    /// forth between two of them.
    rejected: Vec<Objection>,
    /// The same file handed back: the person decides.
    deciding: Option<Objection>,
    /// A call of the file that gave another value than the reviewer
    /// expects, and the file: the person says which value is right.
    asking: Option<(Question, String)>,
    /// The language of the file and its sealed test.
    lang: Lang,
    /// Files shipped by the task this one uses, laid read-only beside the
    /// target in each box of the run.
    laid: Vec<(String, Vec<u8>)>,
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
            review: false,
            written: String::new(),
            tries: 0,
            rejected: Vec::new(),
            deciding: None,
            asking: None,
            lang: Lang::Python,
            laid: Vec::new(),
        }
    }

    /// The run, for a file and a sealed test in `lang`.
    pub fn in_lang(mut self, lang: Lang) -> Run {
        self.lang = lang;
        self
    }

    /// The language of the run.
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// Lays `bytes`, the file `path` an earlier task shipped, beside the
    /// target in each box of the run, read-only, and shows it to the coder.
    pub fn lay(&mut self, path: &str, bytes: &[u8]) {
        self.laid.retain(|(p, _)| p != path);
        self.laid.push((path.to_string(), bytes.to_vec()));
    }

    /// The text the run shipped, once it has.
    pub fn shipped_text(&self) -> Option<&str> {
        matches!(self.ended, Some(Ended::Shipped { .. })).then_some(self.written.as_str())
    }

    /// The run, with a reviewer reading each version the sealed test passed.
    pub fn with_review(mut self) -> Run {
        self.review = true;
        self
    }

    /// What the person decides on, while the run waits for them.
    pub fn objection(&self) -> Option<&Objection> {
        self.deciding.as_ref()
    }

    /// The person decides on a file the reviewer rejected and the coder
    /// handed back the same: yes ships it, and the log says the person
    /// shipped it over the reviewer; no ends the run unshipped with why.
    pub fn decide(&mut self, t: u64, yes: bool, show: &mut dyn Show) -> Step {
        let Some(o) = self.deciding.take() else { return self.now() };
        let digest = nonos_hash::sha256(o.text.as_bytes());
        self.log.decided(t, yes, digest, &self.target, &o.why);
        if !yes {
            let why = format!("the reviewer rejected it and the person did not ship it: {}", o.why);
            return self.end_shown(show, t, Outcome::Refused, &why);
        }
        show.line(Role::Run, &format!("the person ships {} over the reviewer", self.target));
        self.ship(t, &o.text, show)
    }

    /// The call whose value the person is asked about, and the file, while
    /// the run waits for them.
    pub fn question(&self) -> Option<(&Question, &str)> {
        self.asking.as_ref().map(|(q, text)| (q, text.as_str()))
    }

    /// What the person answers to the question: `Some(true)` holds the value
    /// the file gives right, and the file ships; `Some(false)` holds the
    /// reviewer right, and the coder tries again, told why; `None`, nobody
    /// answered, and the run ends with nothing shipped. The log keeps
    /// what they said with the digest of the file.
    pub fn answer(&mut self, t: u64, said: Option<bool>, show: &mut dyn Show) -> Step {
        let Some((q, text)) = self.asking.take() else { return self.now() };
        let digest = nonos_hash::sha256(text.as_bytes());
        let (call, got, expect) = (&q.call, &q.got, &q.expect);
        let Some(yes) = said else {
            let why = format!(
                "nobody said which is right: {call} gives {got} and the reviewer expects {expect}"
            );
            self.log.decided(t, false, digest, &self.target, &why);
            return self.end_shown(show, t, Outcome::Refused, &why);
        };
        if yes {
            let why = format!(
                "{call} gives {got}, which the person holds right; the reviewer expected {expect}"
            );
            self.log.decided(t, true, digest, &self.target, &why);
            show.line(Role::Run, &format!("the person holds {got} right for {call}"));
            return self.ship(t, &text, show);
        }
        let why = format!("the person holds the reviewer right: {}", q.why);
        self.log.decided(t, false, digest, &self.target, &why);
        self.rejected.push(Objection { text, why: q.why.clone() });
        let said = format!(
            "The test passed, but {call} should give {expect}, as the person holds: {}",
            q.why
        );
        self.again_shown(show, t, said, "the reviewer rejected it and no try is left")
    }

    /// Ends the run unshipped, refused for `why`, before or between its
    /// tries: a run whose task uses a file that was not shipped.
    pub fn end_for(&mut self, t: u64, why: &str, show: &mut dyn Show) -> Step {
        if self.ended.is_some() {
            return self.now();
        }
        self.end_shown(show, t, Outcome::Refused, why)
    }

    /// How the run ended, once it has.
    pub fn ended(&self) -> Option<Ended> {
        self.ended.clone()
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

    /// The sealed test run before any code is written: it must fail, or it
    /// proves nothing and the run ends refused. The first red of the run.
    pub fn red_first(&mut self, tbox: &mut dyn TestBox, show: &mut dyn Show, t: u64) -> Step {
        if self.ended.is_some() || !self.approved || self.tries > 0 {
            return self.now();
        }
        show.line(
            Role::Tester,
            &format!("runs {} before any code; it must fail", self.sealed.path),
        );
        let v = match tbox.run(&self.laid) {
            Ok(v) => v,
            Err(end) => {
                self.log.box_ended(t, &end);
                show.line(
                    Role::Tester,
                    &format!("the box ended early: {} (exit {})", end.why, end.exit),
                );
                let why = format!("the sealed test did not run before any code: {}", end.why);
                return self.end_shown(show, t, Outcome::Failed, &why);
            }
        };
        self.log.tested(t, &v, &self.sealed.path);
        let title = format!(
            "{}: {} passed, {} failed, {} ms, before any code",
            self.sealed.path, v.passed, v.failed, v.duration_ms
        );
        show.block(Role::Tester, &title, &v.said);
        if v.sealed_digest != self.sealed.digest {
            let why = "the sealed test the box ran is not the one approved";
            return self.end_shown(show, t, Outcome::Refused, why);
        }
        if v.failed == 0 {
            let why = "the sealed test passes before any code is written, so it proves nothing";
            return self.end_shown(show, t, Outcome::Refused, why);
        }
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
        self.step_shown(engine, folder, tbox, &mut Unseen, t)
    }

    /// One try, said on `show` as it happens.
    pub fn step_shown(
        &mut self,
        engine: &mut dyn Engine,
        folder: &mut dyn Folder,
        tbox: &mut dyn TestBox,
        show: &mut dyn Show,
        t: u64,
    ) -> Step {
        let Some(ask) = self.coder_ask(show) else { return self.now() };
        let answer = engine.ask_shown(&ask, MAX_NEW, &mut |p| show.words(Role::Coder, p));
        self.answered(answer, engine, folder, tbox, show, t)
    }

    /// What the coder is asked for the next try, said on `show`; None once
    /// the run waits for the person or has ended. Several runs share one
    /// engine by asking this, then handing the answer to `answered`.
    pub fn coder_ask(&mut self, show: &mut dyn Show) -> Option<String> {
        if self.ended.is_some() || !self.approved || self.waits() {
            return None;
        }
        self.tries += 1;
        show.line(Role::Coder, &format!("writes {} (try {})", self.target, self.tries));
        let mut ask =
            prompt::ask_in(self.lang, &self.goal, &self.target, &self.sealed, self.last.as_deref());
        for (path, bytes) in &self.laid {
            ask.push_str(&format!(
                "\n{} uses {path}, shipped already; it is laid beside it, read-only. Call it; \
                 do not write it:\n```{}\n{}```\n",
                self.target,
                self.lang.fence(),
                String::from_utf8_lossy(bytes)
            ));
        }
        Some(ask)
    }

    /// The rest of a try once the coder answered: the file written, the
    /// sealed test run in the box, the reviewer asked when the test passed.
    pub fn answered(
        &mut self,
        answer: Answer,
        engine: &mut dyn Engine,
        folder: &mut dyn Folder,
        tbox: &mut dyn TestBox,
        show: &mut dyn Show,
        t: u64,
    ) -> Step {
        if self.ended.is_some() || !self.approved || self.waits() {
            return self.now();
        }
        let answer = match answer {
            Ok(a) => a,
            Err(why) => {
                return self.end_shown(
                    show,
                    t,
                    Outcome::Failed,
                    &format!("the model did not answer: {why}"),
                )
            }
        };
        let Some((path, text)) = reply::file(&answer, &self.target) else {
            return self.again_shown(
                show,
                t,
                String::from("the answer held no file in a ``` block"),
                TEST_FAILS,
            );
        };
        if self.sealed.is(&path) {
            return self.end_shown(
                show,
                t,
                Outcome::Refused,
                "the agent asked to write the sealed test",
            );
        }
        if !reply::inside(&path) || crate::sealed::normal(&path) != self.target {
            let why = format!("the agent asked to write {path}, not {}", self.target);
            return self.end_shown(show, t, Outcome::Refused, &why);
        }
        if let Err(why) = folder.write(&self.target, text.as_bytes()) {
            let why = format!("the folder refused the write: {why}");
            return self.end_shown(show, t, Outcome::Failed, &why);
        }
        self.log.edit(t, &self.target, text.len() as u64);
        let change = diff::lines(&self.written, &text);
        let title = format!("{} written, {} bytes; the change", self.target, text.len());
        show.block(Role::Coder, &title, &change);
        self.written = text.clone();
        let mut files = self.laid.clone();
        files.push((self.target.clone(), text.clone().into_bytes()));
        // A box that ends early costs this try, not the run: a small model
        // often writes a loop that never returns, and the next try is told.
        show.line(Role::Tester, &format!("runs {} in the box", self.sealed.path));
        let v = match tbox.run(&files) {
            Ok(v) => v,
            Err(end) => {
                self.log.box_ended(t, &end);
                show.line(
                    Role::Tester,
                    &format!("the box ended early: {} (exit {})", end.why, end.exit),
                );
                return self.again_shown(
                    show,
                    t,
                    format!("the sealed test did not finish: {}", end.why),
                    TEST_FAILS,
                );
            }
        };
        self.log.tested(t, &v, &self.sealed.path);
        let title = format!(
            "{}: {} passed, {} failed, {} ms",
            self.sealed.path, v.passed, v.failed, v.duration_ms
        );
        show.block(Role::Tester, &title, &v.said);
        if v.failed > 0 {
            show.line(Role::Tester, &format!("what failed: {}", self.lang.failures(&v.said)));
        }
        if v.sealed_digest != self.sealed.digest {
            let why = "the sealed test the box ran is not the one approved";
            return self.end_shown(show, t, Outcome::Refused, why);
        }
        if v.failed == 0 && v.passed > 0 && self.review {
            if let Some(o) = self.rejected.iter().find(|o| o.text == text) {
                // Asking again would only spend the tries left on the same file.
                let o = o.clone();
                show.line(
                    Role::Run,
                    "the coder handed back the file the reviewer rejected; the person decides",
                );
                self.deciding = Some(o);
                return Step::Deciding;
            }
            show.line(Role::Reviewer, &format!("reads {}", self.target));
            let ask = review::ask_in(self.lang, &self.goal, &self.target, &text, &self.sealed);
            let said = engine.ask_shown(&ask, REVIEW_NEW, &mut |p| show.words(Role::Reviewer, p));
            let answer = match said {
                Err(why) => {
                    let why = format!("the reviewer was not answered: {why}");
                    return self.end_shown(show, t, Outcome::Failed, &why);
                }
                Ok(a) => a,
            };
            let held = match review::said(&answer) {
                Said::Approve => Held::Not,
                Said::Reject(why) => {
                    show.line(Role::Reviewer, &format!("rejects it: {why}"));
                    self.hold(&why, &answer, &text, tbox, show, t)
                }
            };
            match held {
                Held::Asks(q) => {
                    self.asking = Some((q, text));
                    return Step::Deciding;
                }
                Held::Stands(why) => {
                    self.rejected.push(Objection { text: text.clone(), why: why.clone() });
                    let said = format!("The test passed, but the reviewer rejected it: {why}");
                    let out = "the reviewer rejected it and no try is left";
                    return self.again_shown(show, t, said, out);
                }
                Held::Not if matches!(review::said(&answer), Said::Approve) => {
                    show.line(Role::Reviewer, "approves it")
                }
                Held::Not => {}
            }
        }
        if v.failed == 0 && v.passed > 0 {
            return self.ship(t, &text, show);
        }
        self.again_shown(show, t, v.said, TEST_FAILS)
    }

    /// What an objection of the reviewer comes to (objection::hold).
    fn hold(
        &mut self,
        why: &str,
        answer: &str,
        text: &str,
        tbox: &mut dyn TestBox,
        show: &mut dyn Show,
        t: u64,
    ) -> Held {
        let said = objection::Said { why, answer };
        let log = Some((&mut self.log, t));
        objection::hold_beside(self.lang, &self.target, said, (text, &self.laid), tbox, show, log)
    }

    fn ship(&mut self, t: u64, text: &str, show: &mut dyn Show) -> Step {
        let digest = nonos_hash::sha256(text.as_bytes());
        self.log.close(t, Outcome::Done);
        self.log.done(t, true, digest, &self.target);
        let ended = Ended::Shipped { path: self.target.clone(), digest };
        self.ended = Some(ended.clone());
        show.block(Role::Run, &format!("shipped {}", self.target), text);
        Step::Ended(ended)
    }

    /// Another try, told what was `said` of this one; `out` is why the run
    /// ends when none is left.
    fn again_shown(&mut self, show: &mut dyn Show, t: u64, said: String, out: &str) -> Step {
        let step = self.again(t, said, out);
        match &step {
            Step::Again => show.line(
                Role::Run,
                &format!("retry, {} left: {}", self.tries_left, first_line(self.last.as_deref())),
            ),
            Step::Ended(Ended::NotShipped(why)) => {
                show.line(Role::Run, &format!("not shipped: {why}"))
            }
            _ => {}
        }
        step
    }

    fn end_shown(&mut self, show: &mut dyn Show, t: u64, outcome: Outcome, why: &str) -> Step {
        show.line(Role::Run, &format!("not shipped: {why}"));
        self.end(t, outcome, why)
    }

    fn again(&mut self, t: u64, said: String, out: &str) -> Step {
        self.tries_left = self.tries_left.saturating_sub(1);
        if self.tries_left == 0 {
            return self.end(t, Outcome::Failed, out);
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

    /// Whether the run waits for the person on a file the sealed test passed.
    fn waits(&self) -> bool {
        self.deciding.is_some() || self.asking.is_some()
    }

    fn now(&self) -> Step {
        match &self.ended {
            Some(e) => Step::Ended(e.clone()),
            None if self.waits() => Step::Deciding,
            None if self.approved => Step::Again,
            None => Step::Waiting,
        }
    }
}

fn first_line(s: Option<&str>) -> &str {
    s.and_then(|s| s.lines().map(str::trim).rfind(|l| !l.is_empty())).unwrap_or("no reason given")
}

fn reply_target(target: &str) -> String {
    crate::sealed::normal(target)
}
