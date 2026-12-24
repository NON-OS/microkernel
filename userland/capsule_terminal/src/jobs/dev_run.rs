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
//! `nonos dev run NAME ...` as a job: the local build started on this
//! screen, its output read and its input fed as any program
//! (command/builtin/dev/start.rs).

use super::classify::Verdict;
use super::stdin_queue::StdinQueue;
use super::tty;
use super::work::JobWork;
use crate::command::builtin::dev;
use crate::term::state::State;

pub(super) fn job(state: &mut State, args: &[&[u8]]) -> Verdict {
    match dev::start(state, args) {
        Ok((pid, app)) => {
            if let Some(app) = app {
                state.jobs.keep_dev_app(pid, app);
            }
            tty::attach(state, pid);
            Verdict::Job(JobWork::ExternalStage {
                pid,
                stdin: StdinQueue::new(true),
                capture: None,
                boxed: None,
            })
        }
        Err(line) => {
            state.scrollback.push_error(line.as_bytes());
            state.last_status = 1;
            Verdict::Handled
        }
    }
}
