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

//! Key events the kernel's input queue had no room for, counted where
//! OP_GET_STATE reads them and said in plain words by the rule the mouse is
//! said by (mouse::drop_run). A dropped key is a press missed or a key that
//! looks held, so it is never left unsaid.

use nonos_libc::slice::debug_held::debug_line_if_held;

use super::counters::Counters;
use crate::mouse::drop_run::Say;

/// Count one key's posts: `ok` false when the queue refused one of them.
pub(super) fn note(counters: &mut Counters, ok: bool) {
    if !ok {
        counters.refused = counters.refused.wrapping_add(1);
    }
    let (run, say) = counters.key_drops.step(u64::from(!ok), ok);
    counters.key_drops = run;
    let line = match say {
        Say::Nothing => return,
        Say::Began => alloc::string::String::from(
            "[driver_ps2] the system's input queue is full; key presses are being dropped\n",
        ),
        Say::Many(n) => {
            alloc::format!("[driver_ps2] {n} key events dropped so far; the queue is full\n")
        }
        Say::Ended(n) => alloc::format!(
            "[driver_ps2] key presses get through again; {n} key events were dropped ({} since \
             start): a key may have been missed, or may look held until pressed again\n",
            counters.refused
        ),
    };
    let _ = debug_line_if_held(line.as_bytes());
}
