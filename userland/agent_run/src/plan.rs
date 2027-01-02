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

//! The planner: the goal of the person in, one or two tasks out, each a target
//! file and the sealed test that proves it, written by the model and shown
//! to the person before any code is asked for. A plan the run cannot hold
//! to is refused by name, never mended: the planner is asked again with the
//! reason, and a refusal of the last of its plans ends the run before it
//! starts.
//!
//! A task may use the file of the task before it (`TASK main.rs USES
//! calc.rs`): a program and the library it calls. Its run waits until that
//! file ships, and ends unshipped when it does not.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::lang::Lang;
use crate::reply::inside;
use crate::sealed::{normal, Sealed};

/// The most tasks one goal is split into.
pub const TASKS_MAX: usize = 2;

/// The plans one goal is given. Each refusal names one reason, and a small
/// model mends one at a time.
pub const PLANS_MAX: usize = 3;

/// One task of a plan: the file the coder writes and its sealed test, and
/// the file of an earlier task it uses, when it uses one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub target: String,
    pub sealed: Sealed,
    pub uses: Option<String>,
}

/// What the planner is asked; `refused` is the reason the last plan was not
/// taken, when there was one.
pub fn ask(goal: &str, refused: Option<&str>) -> String {
    ask_in(Lang::Python, goal, refused)
}

/// `ask`, for work in `lang`.
pub fn ask_in(lang: Lang, goal: &str, refused: Option<&str>) -> String {
    let again = match refused {
        Some(why) => format!("\nYour last plan was refused: {why}. Write the whole plan again.\n"),
        None => String::new(),
    };
    let (name, fence) = (lang.name(), lang.fence());
    let (target, test) = (lang.target("<module>"), lang.test("<module>"));
    format!(
        "You plan {name} work with the standard library alone.\n\
         Goal: {goal}\n\
         Split the goal into one task, or two when it has two separate parts. For each task \
         write a test that fails until the task is done and passes once it is: {harness}. \
         It checks what the goal asks, with real values. When the second task calls the \
         file of the first, end its TASK line with USES and the file of the first.\n\
         Answer with, for each task:\n\
         TASK {target}\n\
         FILE: {test}\n\
         and then the whole test in one ```{fence} block. Write nothing else.\n{again}",
        harness = lang.harness("<module>"),
    ) + lang.program_harness().map_or("", |p| p)
}

/// The tasks of `answer`, or why the plan cannot be taken.
pub fn tasks(answer: &str) -> Result<Vec<Task>, String> {
    tasks_in(Lang::Python, answer)
}

/// `tasks`, for work in `lang`.
pub fn tasks_in(lang: Lang, answer: &str) -> Result<Vec<Task>, String> {
    let mut out: Vec<Task> = Vec::new();
    let mut rest = answer;
    while let Some(at) = find_task(rest) {
        let line_end = rest[at..].find('\n').map_or(rest.len(), |e| at + e);
        let line = rest[at + 4..line_end].trim();
        let (target, uses) = match line.split_once(" USES ") {
            Some((t, u)) => (normal(t.trim()), Some(normal(u.trim()))),
            None => (normal(line), None),
        };
        let after = &rest[line_end..];
        let (path, text, used) = block(after).ok_or_else(|| {
            format!("the task {target} has no test in a ```{} block after it", lang.fence())
        })?;
        rest = &after[used..];
        let mut task = check(lang, &target, &path, &text)?;
        if out.iter().any(|t| t.target == task.target || t.sealed.is(&task.sealed.path)) {
            return Err(format!("{} is named by more than one task", task.target));
        }
        if let Some(u) = uses {
            if !out.iter().any(|t| t.target == u) {
                return Err(format!(
                    "{} uses {u}, which is not the file of a task before it",
                    task.target
                ));
            }
            task.uses = Some(u);
        }
        out.push(task);
        if out.len() > TASKS_MAX {
            return Err(format!("the plan has more than {TASKS_MAX} tasks"));
        }
    }
    if out.is_empty() {
        return Err("the plan names no TASK line".to_string());
    }
    Ok(out)
}

/// The test of a task, held to what a run can prove with it.
fn check(lang: Lang, target: &str, path: &str, text: &str) -> Result<Task, String> {
    let path = normal(path);
    let stem = lang.stem(target).unwrap_or("");
    if !inside(target) || target.contains('/') || stem.is_empty() || !ident(stem) {
        return Err(format!(
            "{target} is not a {} module name in the folder of the run",
            lang.name()
        ));
    }
    if stem.starts_with("test_") || stem.ends_with("_test") {
        return Err(format!("the task file {target} is named as a test"));
    }
    if lang.taken(stem) {
        return Err(format!(
            "{} has a module named {stem} of its own, which the test would import in place of \
             {target}: give the file another name",
            lang.name()
        ));
    }
    let want = lang.test(stem);
    if path != want {
        return Err(format!("the test of {target} is {path}, not {want}"));
    }
    lang.proves(text, stem, &path)?;
    Ok(Task { target: target.to_string(), sealed: Sealed::new(&path, text), uses: None })
}

fn find_task(s: &str) -> Option<usize> {
    let mut at = 0;
    for line in s.split_inclusive('\n') {
        if line.trim_start().starts_with("TASK ") {
            return Some(at + (line.len() - line.trim_start().len()));
        }
        at += line.len();
    }
    None
}

/// The path and body of the first fenced block of `s`, and how much of `s`
/// it took, with its `FILE:` line, which must come before it.
fn block(s: &str) -> Option<(String, String, usize)> {
    let open = s.find("```")?;
    if s[..open].contains("TASK ") {
        return None;
    }
    let path = s[..open].lines().find_map(|l| l.trim().strip_prefix("FILE:"))?.trim().to_string();
    let body_at = open + s[open..].find('\n')? + 1;
    let close = s[body_at..].find("```")? + body_at;
    Some((path, s[body_at..close].to_string(), close + 3))
}

fn ident(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_')
        && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}
