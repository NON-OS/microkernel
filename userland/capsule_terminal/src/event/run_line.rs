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

use nonos_libc::mk_time_millis;
use nonos_shell::glob::glob_line;

use super::assignments::{self, Lead};
use super::print_started::print_started;
use crate::command;
use crate::jobs;
use crate::term::state::State;

/// Run each statement of `line`, gated by `&&` and `||`, until a foreground job or exit.
pub(super) fn run_line(state: &mut State, line: &[u8]) -> command::Outcome {
    let mut outcome = command::Outcome::Repaint;
    let mut prev_status: i32 = state.last_status;
    for command::Stmt { conn, body, background } in command::split_program(line) {
        let go = match conn {
            command::Conn::Always => true,
            command::Conn::And => prev_status == 0,
            command::Conn::Or => prev_status != 0,
        };
        if !go {
            continue;
        }
        let (lead, rest) = match nonos_shell::start_lead::split(body) {
            Ok(split) => split,
            Err(why) => {
                state.scrollback.push_error(why);
                (state.last_status, prev_status) = (1, 1);
                continue;
            }
        };
        let aliased = command::alias_expand(rest, &state.aliases);
        let expanded = command::expand(&aliased, &state.vars, prev_status);
        state.last_status = 0;
        let globbed = glob_line(&expanded, &mut |dir| command::builtin::fs::glob_dir(state, dir));
        let globbed = match globbed {
            Ok(line) => line,
            Err(why) => {
                state.scrollback.push_error(why);
                (state.last_status, prev_status) = (1, 1);
                continue;
            }
        };
        let argv = command::parse(&globbed);
        if argv.cut {
            state.scrollback.push_error(command::parse::TOO_MANY);
            (state.last_status, prev_status) = (1, 1);
            continue;
        }
        if let Lead::Done(held) = assignments::take(state, &lead, argv.argc == 0, prev_status) {
            let status = i32::from(!held);
            (state.last_status, prev_status) = (status, status);
            continue;
        }
        let args = &argv.argv[..argv.argc];
        match jobs::is_job_command(state, args) {
            jobs::Verdict::Job(work) => {
                let id = jobs::submit(state, body, background, work);
                if background {
                    print_started(state, id);
                    prev_status = state.last_status;
                    continue;
                }
                state.fg_running = true;
                state.fg_started_ms = mk_time_millis();
                break;
            }
            jobs::Verdict::Handled => {
                prev_status = state.last_status;
                continue;
            }
            jobs::Verdict::Instant => {}
        }
        if let command::Outcome::Exit = command::run(state, &argv) {
            outcome = command::Outcome::Exit;
            break;
        }
        if state.fg_running {
            break;
        }
        prev_status = state.last_status;
    }
    // A job already started with them; no later start may take them.
    state.start_env.clear();
    outcome
}
