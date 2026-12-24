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

//! Touchpad input the kernel's input queue had no room for, counted and said
//! in plain words (drop_run): the count is the one the health op reports.
//! The driver that compiles this file names itself in its lines by SAYS.

use alloc::format;

use super::drop_run::Say;
use super::SAYS;
use crate::state::State;

/// Count one report's posts: `ok` false when the queue refused one of them.
pub fn note(state: &mut State, ok: bool) {
    if !ok {
        state.post_failures = state.post_failures.wrapping_add(1);
    }
    let (run, say) = state.drops.step(u64::from(!ok), ok);
    state.drops = run;
    match say {
        Say::Nothing => {}
        Say::Began => crate::diag::line(format!(
            "{SAYS} the system's input queue is full; touchpad input is being dropped\n"
        )),
        Say::Many(n) => crate::diag::line(format!(
            "{SAYS} {n} touchpad reports dropped so far; the input queue is full\n"
        )),
        Say::Ended(n) => crate::diag::line(format!(
            "{SAYS} touchpad input gets through again; {n} reports were dropped ({} since \
             start): the pointer may have jumped or a click gone missing\n",
            state.post_failures
        )),
    }
}
