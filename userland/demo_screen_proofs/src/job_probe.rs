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

//! What tests/terminal_jobs reads and sets in a Terminal's tab: the lines it
//! holds, its jobs and what each is doing, and a job put in front of the
//! prompt as one the Terminal started would be.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_vt::Pos;

use crate::jobs::{JobEnv, JobState, JobWork, StdinQueue};
use crate::term::Terminal;

/// Every line the tab in front holds, history and screen, trailing blanks cut.
pub fn lines(t: &Terminal) -> Vec<String> {
    let vt = &t.cur_ref().scrollback.vt;
    let (a, b) =
        (Pos { line: vt.first_line(), col: 0 }, Pos { line: vt.last_line(), col: vt.cols() });
    vt.text_between(a, b, false).lines().map(|l| String::from(l.trim_end())).collect()
}

/// What job `id` is doing, `running`, `paused` or `done`, and whether it is
/// behind the prompt.
pub fn job(t: &Terminal, id: u32) -> Option<(&'static str, bool)> {
    let j = t.cur_ref().jobs.get(id)?;
    let state = match j.state {
        JobState::Running => "running",
        JobState::Paused => "paused",
        JobState::Done => "done",
    };
    Some((state, j.background))
}

/// How many jobs the tab holds.
pub fn jobs(t: &Terminal) -> usize {
    t.cur_ref().jobs.iter().count()
}

/// Whether a job holds the keys, and the status the prompt has.
pub fn in_front(t: &Terminal) -> bool {
    t.cur_ref().fg_running
}

pub fn last_status(t: &Terminal) -> i32 {
    t.cur_ref().last_status
}

/// Bytes the tab has been fed, which grows as a job prints.
pub fn fed(t: &Terminal) -> u64 {
    t.cur_ref().scrollback.fed
}

/// A job in front of the prompt run as `cmd`: the program `pid` when given,
/// else work that is ending and cannot pause. Its number.
pub fn put_in_front(t: &mut Terminal, cmd: &str, pid: Option<u32>) -> u32 {
    let s = t.cur();
    let env = JobEnv { cwd: Vec::new(), vars: Vec::new(), aliases: Vec::new() };
    let work = match pid {
        Some(pid) => JobWork::ExternalStage {
            pid,
            stdin: StdinQueue::new(false),
            capture: None,
            boxed: None,
        },
        None => JobWork::Noop,
    };
    let id = s.jobs.add(cmd.as_bytes(), false, work, env);
    s.open_block([0; 8]);
    s.fg_running = true;
    id
}

/// Job `id` behind the prompt, the prompt back, as `cmd &` leaves it.
pub fn put_behind(t: &mut Terminal, id: u32) {
    let s = t.cur();
    if let Some(j) = s.jobs.get_mut(id) {
        j.background = true;
    }
    s.fg_running = false;
}
