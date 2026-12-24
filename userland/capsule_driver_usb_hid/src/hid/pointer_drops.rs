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

//! Pointer input the kernel's input queue had no room for, counted where
//! GET_STATE reads it and said in plain words by the rule of drop_run, one
//! run for each mouse or tablet.

use nonos_libc::slice::bytes::debug_line;

use super::drop_run::{DropRun, Say};
use super::post_failures::{count_pointer, pointer_post_failures};

/// Count one report's posts: `ok` false when the queue refused one of them.
pub fn note(run: &mut DropRun, ok: bool) {
    count_pointer(ok);
    let (next, say) = run.step(u64::from(!ok), ok);
    *run = next;
    let line = match say {
        Say::Nothing => return,
        Say::Began => alloc::string::String::from(
            "[usb-hid] the system's input queue is full; pointer input is being dropped\n",
        ),
        Say::Many(n) => {
            alloc::format!("[usb-hid] {n} pointer reports dropped so far; the queue is full\n")
        }
        Say::Ended(n) => alloc::format!(
            "[usb-hid] pointer input gets through again; {n} reports were dropped ({} since \
             start): the pointer may have jumped or a click gone missing\n",
            pointer_post_failures()
        ),
    };
    let _ = debug_line(line.as_bytes());
}
