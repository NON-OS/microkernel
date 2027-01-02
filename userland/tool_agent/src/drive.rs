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

//! One goal, start to end: the planner writes the tasks and their sealed
//! tests, the person sees each test and says yes or no, and then each task
//! is tried until its sealed test passes and the reviewer approves, its
//! tries run out, or it is refused. With two tasks, the coder is asked for
//! both from sessions open at the same time; the box runs one test at a
//! time. A task whose coder hands back the very file the reviewer rejected
//! stops trying, and the person decides whether it ships as it is; each
//! such task is asked on its own. The log of each task is kept after each
//! step.

use std::io::Write;

use agent_run::plan::{self, Task};
use agent_run::run::{Ended, Run};
use agent_run::tide::{Clock, Together};
use agent_run::{Engine, Folder, Lang, Role, Sealed, Show, TestBox};
use nonos_eventlog::LogHeader;

use crate::print::{Printer, Task as Shown};

/// The most new tokens of a plan and of a file.
pub const PLAN_NEW: u32 = 1024;
pub const FILE_NEW: u32 = 1024;
/// The tries of each task.
pub const TRIES: u8 = 4;

/// The coder model, which can also answer several asks in the same waves.
pub trait Coder {
    fn engine(&mut self) -> &mut dyn Engine;
    fn together(&mut self, asks: &[(&str, u32)], piece: &mut dyn FnMut(usize, &str)) -> Together;
}

impl<W: agent_run::tide::Wire, T: agent_run::tide::Tokenizer, C: Clock> Coder
    for agent_run::tide::Tide<W, T, C>
{
    fn engine(&mut self) -> &mut dyn Engine {
        self
    }
    fn together(&mut self, asks: &[(&str, u32)], piece: &mut dyn FnMut(usize, &str)) -> Together {
        self.ask_together(asks, piece)
    }
}

/// The person at the Terminal: the line they typed, None at the end of input.
pub trait Person {
    fn answer(&mut self) -> Option<String>;
}

/// A test box for each sealed test.
pub trait Boxes {
    /// A box for `sealed`, the sealed test of task `task` (from 1).
    fn test_box(&mut self, task: usize, sealed: &Sealed) -> Box<dyn TestBox + '_>;
}

/// Where the log of each task is kept.
pub trait Logs {
    /// The header of the log of task `task` (from 1).
    fn header(&mut self, task: usize) -> LogHeader;
    /// Keeps the log of task `task` as it now stands.
    fn keep(&mut self, task: usize, log: &[u8]);
}

/// What the goal runs with besides the model and the person.
pub struct Ports<'a> {
    pub folder: &'a mut dyn Folder,
    pub boxes: &'a mut dyn Boxes,
    pub logs: &'a mut dyn Logs,
    pub clock: &'a mut dyn Clock,
}

/// How a goal ended: what each task ended with, and the status the command
/// exits with: 0 when every task shipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    pub ended: Vec<(String, Ended)>,
    pub code: i32,
}

/// The status when the planner gave no plan, and when a task did not ship.
pub const NO_PLAN: i32 = 3;
pub const NOT_SHIPPED: i32 = 1;
/// Whether the line the person typed is a yes.
pub fn is_yes(line: &str) -> bool {
    matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/// The tasks of `goal`, the planner asked up to `plan::PLANS_MAX` times, each
/// time with the reason the last plan was refused; or why there are none.
pub fn plan_of<W: Write>(
    goal: &str,
    coder: &mut dyn Coder,
    out: &mut Printer<W>,
) -> Result<Vec<Task>, String> {
    plan_in(Lang::Python, goal, coder, out)
}

/// `plan_of`, for work in `lang`.
pub fn plan_in<W: Write>(
    lang: Lang,
    goal: &str,
    coder: &mut dyn Coder,
    out: &mut Printer<W>,
) -> Result<Vec<Task>, String> {
    let mut refused: Option<String> = None;
    for _ in 0..plan::PLANS_MAX {
        out.line(Role::Planner.name(), &format!("plans the goal: {goal}"));
        let ask = plan::ask_in(lang, goal, refused.as_deref());
        let answer = coder
            .engine()
            .ask_shown(&ask, PLAN_NEW, &mut |p| out.words(Role::Planner.name(), p))
            .map_err(|why| format!("the model did not answer the planner: {why}"))?;
        match plan::tasks_in(lang, &answer) {
            Ok(tasks) => return Ok(tasks),
            Err(why) => {
                out.line(Role::Planner.name(), &format!("the plan was refused: {why}"));
                refused = Some(why);
            }
        }
    }
    Err(format!("no plan the run can hold to: {}", refused.unwrap_or_default()))
}

/// The whole goal.
pub fn goal<W: Write>(
    goal: &str,
    coder: &mut dyn Coder,
    person: &mut dyn Person,
    ports: Ports<'_>,
    out: &mut Printer<W>,
) -> Done {
    goal_in(Lang::Python, goal, coder, person, ports, out)
}

/// The whole goal, in `lang`.
pub fn goal_in<W: Write>(
    lang: Lang,
    goal: &str,
    coder: &mut dyn Coder,
    person: &mut dyn Person,
    ports: Ports<'_>,
    out: &mut Printer<W>,
) -> Done {
    let Ports { folder, boxes, logs, clock } = ports;
    let begun = clock.now_ms();
    if lang != Lang::Python {
        let image = lang.image().unwrap_or("");
        out.line(
            Role::Run.name(),
            &format!(
                "the files are {}; each test is built in the {image} image of the box",
                lang.name()
            ),
        );
    }
    step(out, 1, "the planner writes a sealed test for each file");
    let tasks = match plan_in(lang, goal, coder, out) {
        Ok(t) => t,
        Err(why) => {
            out.line(Role::Run.name(), &format!("not started: {why}"));
            if let Some(s) = goal_sentence(0, 0) {
                out.line(Role::Run.name(), &s);
            }
            took(out, clock.now_ms().saturating_sub(begun));
            out.end();
            return Done { ended: vec![], code: NO_PLAN };
        }
    };
    let tag = |i: usize| if tasks.len() > 1 { i + 1 } else { 0 };
    let mut runs: Vec<Run> = Vec::new();
    for (i, t) in tasks.iter().enumerate() {
        let title = format!("the sealed test of {}: {}", t.target, t.sealed.path);
        Shown { to: out, task: tag(i) }.block(Role::Planner, &title, &t.sealed.text);
        let header = logs.header(i + 1);
        let run = Run::new(goal, &t.target, t.sealed.clone(), TRIES, header, clock.now_ms());
        runs.push(run.in_lang(lang).with_review());
    }
    let targets: Vec<&str> = tasks.iter().map(|t| t.target.as_str()).collect();
    step(out, 2, "you read the tests and say yes or no");
    out.line(
        Role::Run.name(),
        &format!(
            "type yes to have the coder write {} against these tests; anything else stops here",
            targets.join(" and ")
        ),
    );
    let yes = person.answer().is_some_and(|l| is_yes(&l));
    for (i, r) in runs.iter_mut().enumerate() {
        r.approve(clock.now_ms(), yes);
        logs.keep(i + 1, r.log.w.bytes());
    }
    if !yes {
        out.line(Role::Run.name(), "stopped before any code: the tests were not approved");
        return finish(&runs, out, clock.now_ms().saturating_sub(begun));
    }
    // A task that uses the file of another waits until that file ships.
    let uses: Vec<Option<usize>> = tasks
        .iter()
        .map(|t| t.uses.as_ref().and_then(|u| tasks.iter().position(|x| &x.target == u)))
        .collect();
    let mut waiting: Vec<bool> = uses.iter().map(Option::is_some).collect();
    // Each sealed test fails first, before any code, or it proves nothing.
    step(out, 3, "each test runs before any code, and must fail");
    for (i, r) in runs.iter_mut().enumerate() {
        if waiting[i] {
            let used = uses[i].map_or("", |d| tasks[d].target.as_str());
            let line = format!("{} waits until {used}, which it uses, ships", r.target);
            Shown { to: out, task: tag(i) }.line(Role::Run, &line);
            continue;
        }
        let sealed = r.sealed.clone();
        let mut tbox = boxes.test_box(i + 1, &sealed);
        r.red_first(tbox.as_mut(), &mut Shown { to: out, task: tag(i) }, clock.now_ms());
        logs.keep(i + 1, r.log.w.bytes());
    }
    let mut stepped = false;
    loop {
        if !stepped && runs.iter().any(|r| r.ended().is_none()) {
            step(
                out,
                4,
                "the coder writes, the tester builds and runs the test, the reviewer reads",
            );
            stepped = true;
        }
        for i in 0..runs.len() {
            let Some(d) = uses[i].filter(|_| waiting[i]) else { continue };
            let used = runs[d].target.clone();
            let now = clock.now_ms();
            match runs[d].ended() {
                None => continue,
                Some(Ended::Shipped { .. }) => {
                    waiting[i] = false;
                    let mut shown = Shown { to: out, task: tag(i) };
                    let line = format!("{used} shipped; {}, which uses it, starts", runs[i].target);
                    shown.line(Role::Run, &line);
                    let text = runs[d].shipped_text().unwrap_or("").as_bytes().to_vec();
                    runs[i].lay(&used, &text);
                    let sealed = runs[i].sealed.clone();
                    let mut tbox = boxes.test_box(i + 1, &sealed);
                    runs[i].red_first(tbox.as_mut(), &mut shown, now);
                }
                Some(Ended::NotShipped(_)) => {
                    waiting[i] = false;
                    let why = format!("{used}, the file it uses, was not shipped");
                    runs[i].end_for(now, &why, &mut Shown { to: out, task: tag(i) });
                }
            }
            logs.keep(i + 1, runs[i].log.w.bytes());
        }
        let mut asks: Vec<(usize, String)> = Vec::new();
        for (i, r) in runs.iter_mut().enumerate() {
            if waiting[i] {
                continue;
            }
            if let Some(a) = r.coder_ask(&mut Shown { to: out, task: tag(i) }) {
                asks.push((i, a));
            }
        }
        if asks.is_empty() {
            break;
        }
        let whos: Vec<String> =
            asks.iter().map(|(i, _)| Shown { to: out, task: tag(*i) }.who(Role::Coder)).collect();
        let answers = if asks.len() == 1 {
            vec![coder.engine().ask_shown(&asks[0].1, FILE_NEW, &mut |p| out.words(&whos[0], p))]
        } else {
            let n = asks.len();
            out.line(
                Role::Run.name(),
                &format!("the coder writes {n} tasks in the same waves of engine.tide"),
            );
            let list: Vec<(&str, u32)> = asks.iter().map(|(_, a)| (a.as_str(), FILE_NEW)).collect();
            let got = coder.together(&list, &mut |k, p| out.words(&whos[k], p));
            if got.held < n {
                let why = got.refused.unwrap_or("it opened fewer sessions");
                let line = format!(
                    "engine.tide held {} of {n} sessions at once ({why}); the rest waited",
                    got.held
                );
                out.line(Role::Run.name(), &line);
            }
            got.answers
        };
        for ((i, _), answer) in asks.iter().zip(answers) {
            let sealed = runs[*i].sealed.clone();
            let mut tbox = boxes.test_box(i + 1, &sealed);
            let mut shown = Shown { to: out, task: tag(*i) };
            let now = clock.now_ms();
            runs[*i].answered(answer, coder.engine(), folder, tbox.as_mut(), &mut shown, now);
            logs.keep(i + 1, runs[*i].log.w.bytes());
        }
        for (i, r) in runs.iter_mut().enumerate() {
            if decide(r, person, &mut Shown { to: out, task: tag(i) }, clock.now_ms()) {
                logs.keep(i + 1, r.log.w.bytes());
            }
        }
    }
    finish(&runs, out, clock.now_ms().saturating_sub(begun))
}

/// The steps of a goal, as the person is told each one starts.
pub const STEPS: usize = 4;

fn step<W: Write>(out: &mut Printer<W>, n: usize, what: &str) {
    out.line(Role::Run.name(), &format!("step {n} of {STEPS}: {what}"));
}

/// The line that asks the person to decide over the reviewer.
pub const SHIP_ASK: &str = "type yes to ship it as it is; anything else stops here";

/// When `run` waits for the person on a file the reviewer rejected and the
/// coder handed back the same: they see the file, that the sealed test
/// passed and the words of the reviewer, and a yes ships it; anything
/// else, or the end of input, ends it unshipped. Whether they were asked.
pub fn decide(run: &mut Run, person: &mut dyn Person, show: &mut dyn Show, t: u64) -> bool {
    if ask_value(run, person, show, t) {
        return true;
    }
    let Some(o) = run.objection().cloned() else { return false };
    let title = format!("{}, handed back the same after the reviewer rejected it", run.target);
    show.block(Role::Run, &title, &o.text);
    show.line(Role::Tester, &format!("{} passed with this file", run.sealed.path));
    show.line(Role::Reviewer, &format!("rejected it: {}", o.why));
    show.line(Role::Run, SHIP_ASK);
    let yes = person.answer().is_some_and(|l| is_yes(&l));
    run.decide(t, yes, show);
    true
}

/// The line that asks the person which value of a call is right.
pub const VALUE_ASK: &str =
    "type yes if the file gives the right value, and it ships; anything else holds the reviewer \
     right, and the coder tries again";

/// When `run` asks which value of a call is right: the person sees the
/// file, that the sealed test passed, the call, what the file gives and
/// what the reviewer expects. A yes ships the file; anything else sends
/// the coder back with the objection; the end of input, nobody to ask,
/// ends the task with nothing shipped. Whether they were asked.
pub fn ask_value(run: &mut Run, person: &mut dyn Person, show: &mut dyn Show, t: u64) -> bool {
    let Some((q, text)) = run.question() else { return false };
    let (q, text) = (q.clone(), text.to_string());
    let title = format!("{}, which the reviewer rejected", run.target);
    show.block(Role::Run, &title, &text);
    show.line(Role::Tester, &format!("{} passed with this file", run.sealed.path));
    show.line(Role::Reviewer, &format!("expects {} to give {}", q.call, q.expect));
    show.line(Role::Tester, &format!("the box ran {}: the file gives {}", q.call, q.got));
    show.line(Role::Run, &format!("which is right for {}: {} or {}?", q.call, q.got, q.expect));
    show.line(Role::Run, VALUE_ASK);
    let said = person.answer().map(|l| is_yes(&l));
    run.answer(t, said, show);
    true
}

/// What a person reads at the end of a goal that failed, whole or in part:
/// one plain sentence; none when every file shipped.
pub fn goal_sentence(shipped: usize, of: usize) -> Option<String> {
    match (shipped, of) {
        (0, _) => Some(String::from("The goal was not met: nothing was shipped.")),
        (s, n) if s < n => Some(format!("The goal was met in part: {s} of {n} files shipped.")),
        _ => None,
    }
}

/// The end of each task, said, and the status of the command.
/// How long the goal took, from the first ask of the planner to its end.
fn took<W: Write>(out: &mut Printer<W>, ms: u64) {
    let secs = ms as f64 / 1000.0;
    out.line(Role::Run.name(), &format!("the goal took {secs:.1} s, from the plan to the end"));
}

fn finish<W: Write>(runs: &[Run], out: &mut Printer<W>, took_ms: u64) -> Done {
    let mut ended = Vec::new();
    let mut code = 0;
    for r in runs {
        let e = r.ended().unwrap_or_else(|| Ended::NotShipped(String::from("the run did not end")));
        match &e {
            Ended::Shipped { path, digest } => {
                let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
                out.line(Role::Run.name(), &format!("{path}: shipped, sha256 {hex}"));
            }
            Ended::NotShipped(why) => {
                code = NOT_SHIPPED;
                out.line(Role::Run.name(), &format!("{}: not shipped: {why}", r.target));
            }
        }
        ended.push((r.target.clone(), e));
    }
    if runs.is_empty() {
        code = NOT_SHIPPED;
    }
    let shipped = ended.iter().filter(|(_, e)| matches!(e, Ended::Shipped { .. })).count();
    if let Some(s) = goal_sentence(shipped, ended.len()) {
        out.line(Role::Run.name(), &s);
    }
    took(out, took_ms);
    out.end();
    Done { ended, code }
}
