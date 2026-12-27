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

//! Whether the optional extras of a bring-up are to blame for an attempt
//! that failed, for the attempts in this process (admin/hmb/budget.rs).

use core::sync::atomic::{AtomicBool, Ordering};

use crate::admin::hmb::{extras_allowed, mark_after};
use crate::log::{emit, Line};

/// Set when an attempt that asked for the extras failed, cleared when one
/// without them failed too; the bring-up schedule runs every attempt in
/// this one process, so it holds across them.
static EXTRAS_FAILED: AtomicBool = AtomicBool::new(false);

/// Whether this attempt asks for the extras.
pub fn extras() -> bool {
    extras_allowed(EXTRAS_FAILED.load(Ordering::Relaxed))
}

/// An attempt failed, having `asked` for the extras or not.
pub fn attempt_failed(asked: bool) {
    let was = EXTRAS_FAILED.load(Ordering::Relaxed);
    let now = mark_after(was, asked, true);
    EXTRAS_FAILED.store(now, Ordering::Relaxed);
    let mut line = Line::new();
    match (was, now) {
        (false, true) => {
            line.text(b"attempt failed with host memory buffer and queue count asked; ")
        }
        (true, false) => line.text(b"attempt failed without host memory buffer and queue count; "),
        _ => return,
    };
    line.text(if now { b"the next asks for neither" } else { b"the next asks for both again" });
    emit(&mut line);
}
