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

//! A CPU whose current process job control has stopped, and nothing else to
//! run: it must not return into that process.

use super::super::super::selection::{is_dead, switch_to_process};
use super::super::hand_off::count_switch;
use super::idle::{idle_until_interrupt, select_marked_idle};

/*
 * Wait off `pid` until something else may run here or `pid` is continued.
 * The process stays Ready and queued with its registers saved, as at any
 * preemption, so a continue needs only to clear its flag. Until then this
 * CPU runs whatever else is picked, and halts between picks with interrupts
 * open, as a yield with nothing to run does. It comes back here only when a
 * pick hands `pid` to it again, which `claim` allows only once the flag is
 * clear; it returns then, into `pid`. A `pid` killed meanwhile waits the way
 * an exiting process does.
 */
pub(crate) fn wait_out_stop(pid: u32) {
    loop {
        if is_dead(pid) {
            crate::process::exit::park_dead(pid);
        }
        match select_marked_idle() {
            Some(next) if next != pid => {
                count_switch(next);
                switch_to_process(next);
                if is_dead(pid) {
                    continue;
                }
                return;
            }
            Some(_) => return,
            None => idle_until_interrupt(),
        }
    }
}
