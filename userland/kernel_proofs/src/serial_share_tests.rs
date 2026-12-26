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

//! The share of the serial console each program has
//! (src/syscall/microkernel/serial_share/quota.rs, as it ships): a program
//! echoes up to its share a window, what passes it is not echoed and is said
//! once its next window opens, and a program writing without end leaves the
//! log tail of src/sys/serial/tail.rs holding the lines of the others.

#[path = "../../../src/syscall/microkernel/serial_share/quota.rs"]
mod quota;

use quota::{Echo, Quota, SHARE, SLOTS, WINDOW_MS};
use std::collections::VecDeque;

const TAIL: &str = include_str!("../../../src/sys/serial/tail.rs");
/// The bytes the log tail holds, as tail.rs ships it.
const CAPACITY: usize = 64 * 1024;
/// The most one MkDebug or stdout write echoes.
const WRITE: usize = 256;

#[test]
fn the_tail_is_the_size_the_share_is_drawn_from() {
    assert!(TAIL.contains("pub const CAPACITY: usize = 64 * 1024;"));
    const { assert!(4 * SHARE <= CAPACITY, "no program writes a tail's worth in a window") };
}

#[test]
fn a_program_echoes_its_share_a_window_and_hears_what_it_lost() {
    let mut q = Quota::new();
    let writes = SHARE / WRITE;
    for i in 0..writes {
        assert_eq!(q.admit(5, WRITE, 1_000), Echo::Write, "write {i}");
    }
    for _ in 0..10 {
        assert_eq!(q.admit(5, WRITE, 2_000), Echo::Not);
    }
    assert_eq!(q.admit(5, 1, 3_000), Echo::Not, "a byte past the share is past it");
    assert_eq!(q.admit(5, WRITE, WINDOW_MS + 1), Echo::After(5, 10 * WRITE as u64 + 1));
    assert_eq!(q.admit(5, WRITE, WINDOW_MS + 2), Echo::Write, "said once");
}

#[test]
fn a_program_past_its_share_takes_nothing_from_another() {
    let mut q = Quota::new();
    for _ in 0..(4 * SHARE / WRITE) {
        q.admit(9, WRITE, 500);
    }
    for g in [10, 11, 12] {
        for _ in 0..(SHARE / WRITE) {
            assert_eq!(q.admit(g, WRITE, 600), Echo::Write, "program {g}");
        }
    }
}

#[test]
fn more_programs_than_slots_share_one_share_past_them() {
    let mut q = Quota::new();
    for g in 0..(SLOTS as u32 - 1) {
        assert_eq!(q.admit(g, WRITE, 0), Echo::Write);
    }
    // The last slot and every program past it: one share between them.
    let mut echoed = 0;
    for i in 0..(4 * SHARE / WRITE) {
        let g = SLOTS as u32 - 1 + (i as u32 % 7);
        if q.admit(g, WRITE, 1) == Echo::Write {
            echoed += WRITE;
        }
    }
    assert_eq!(echoed, SHARE);
    // A slot whose window has closed is taken by the next program.
    assert_eq!(q.admit(1_000, WRITE, WINDOW_MS), Echo::Write);
}

/// The log tail as tail.rs keeps it: the last CAPACITY bytes written.
struct Tail(VecDeque<(u32, usize)>, usize);

impl Tail {
    fn write(&mut self, group: u32, n: usize) {
        self.0.push_back((group, n));
        self.1 += n;
        while self.1 > CAPACITY {
            let (g, m) = self.0.pop_front().expect("held");
            self.1 -= m;
            if self.1 < CAPACITY {
                let back = CAPACITY - self.1;
                self.0.push_front((g, back));
                self.1 = CAPACITY;
            }
        }
    }

    fn holds(&self, group: u32) -> usize {
        self.0.iter().filter(|e| e.0 == group).map(|e| e.1).sum()
    }
}

/// A program writing without end, one write a millisecond for `ms`, and
/// another that wrote one line before it began: what the tail holds of it.
fn after_flood(ms: u64, quota: bool) -> usize {
    let mut q = Quota::new();
    let mut tail = Tail(VecDeque::new(), 0);
    if q.admit(2, 80, 0) != Echo::Not {
        tail.write(2, 80);
    }
    for t in 1..=ms {
        if !quota || q.admit(3, WRITE, t) != Echo::Not {
            tail.write(3, WRITE);
        }
    }
    tail.holds(2)
}

#[test]
fn a_flood_from_one_program_leaves_the_line_of_another_in_the_tail() {
    let windows = (CAPACITY / SHARE) as u64 - 1;
    assert_eq!(after_flood(windows * WINDOW_MS, true), 80, "after {windows} windows of it");
    assert_eq!(after_flood(windows * WINDOW_MS, false), 0, "without the share it is gone");
}
