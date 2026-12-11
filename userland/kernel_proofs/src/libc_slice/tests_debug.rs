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
//! Each byte call hands the kernel the pointer of its borrow and length; the
//! A process without Debug asks the kernel once and then makes no MkDebug
//! call at all, so no refusal is logged for any of its lines.

use super::slice::debug_held::{debug_line_if_held, CAP_DEBUG};
use super::syscall::*;

#[test]
fn without_debug_one_question_and_no_mkdebug() {
    SEEN.with(|s| s.borrow_mut().clear());
    ANSWER.with(|a| *a.borrow_mut() = 0);
    for _ in 0..5 {
        assert_eq!(debug_line_if_held(b"[X] a line\n"), 0);
    }
    assert_eq!(debug_line_if_held(b""), -22, "an empty line is refused before any call");
    let seen = SEEN.with(|s| s.borrow().clone());
    assert_eq!(seen.iter().filter(|c| c.0 == N_MK_CAP_CHECK).count(), 1, "asked once");
    assert_eq!(seen.iter().find(|c| c.0 == N_MK_CAP_CHECK).unwrap().1[1], CAP_DEBUG);
    assert!(seen.iter().all(|c| c.0 != N_MK_DEBUG), "no MkDebug: {seen:?}");
}
