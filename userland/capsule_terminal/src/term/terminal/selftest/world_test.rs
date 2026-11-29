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

//! The world's jobs board, held to its keys: Enter on a job running behind
//! types `fg <id>`, on one in front steps in typing nothing, on one that
//! ended does nothing; the pick stays on its job as the list changes.

use alloc::vec;
use alloc::vec::Vec;

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER};

use super::mark;
use crate::world::book::Turn;
use crate::world::work::{Board, JobLine};

fn job(id: u32, running: bool, background: bool, status: i32) -> JobLine {
    JobLine { id, cmd: Vec::from(&b"ping 10.0.2.2"[..]), running, background, status }
}

fn opened(rows: Vec<JobLine>) -> Board {
    let mut b = Board::default();
    b.open();
    b.set(rows);
    b
}

pub fn run() {
    let mut b = opened(vec![job(1, true, false, 0), job(2, true, true, 0)]);
    let _ = b.key(KEY_DOWN);
    let took = b.key(KEY_ENTER) == Turn::Took;
    mark(b"board-fg", took && b.typed.as_deref() == Some(&b"fg 2"[..]) && !b.open);

    let mut b = opened(vec![job(1, true, false, 0)]);
    let took = b.key(KEY_ENTER) == Turn::Took;
    mark(b"board-front", took && b.typed.is_none());

    let mut b = opened(vec![job(3, false, true, 1)]);
    mark(b"board-ended", b.key(KEY_ENTER) == Turn::Nothing && b.open);

    let mut b = opened(vec![job(4, true, true, 0), job(5, true, true, 0)]);
    let _ = b.key(KEY_DOWN);
    b.set(vec![job(5, true, true, 0)]);
    let _ = b.key(KEY_ENTER);
    mark(b"board-keeps-pick", b.typed.as_deref() == Some(&b"fg 5"[..]));

    let mut b = opened(Vec::new());
    mark(b"board-empty", b.key(KEY_ENTER) == Turn::Nothing && b.key(KEY_DOWN) == Turn::Nothing);
}
