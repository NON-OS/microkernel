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

//! FUTEX_REQUEUE and FUTEX_CMP_REQUEUE answer, as Linux futex_requeue
//! does, the waiters they woke and the waiters they moved, both forms.

use crate::linux::abi::errno::EAGAIN;
use crate::linux::call::futex_requeue::requeue;
use crate::linux::guest::Guest;
use crate::linux::serve::Answer;

const A: u64 = 0x1_0000;
const B: u64 = A + 4;

/// Threads 1 to `n` parked on A, the word at A holding 7.
fn parked(n: u32) -> Guest {
    let mem = [7u32, 0].map(u32::to_le_bytes).concat();
    let mut g = Guest { base: A, mem, ..Guest::default() };
    g.waits = (1..=n).map(|t| (t, A)).collect();
    g
}

fn answer(g: &mut Guest, wake: u64, moved: u64, expect: Option<u32>) -> i64 {
    let Answer::Reply(v) = requeue(g, [A, wake, moved, B], expect) else { panic!("parked") };
    v as i64
}

#[test]
fn plain_requeue_answers_the_woken_and_the_moved() {
    let mut g = parked(4);
    assert_eq!(answer(&mut g, 1, 2, None), 3, "one woken and two moved");
    assert_eq!(g.waits, [(2, B), (3, B), (4, A)]);
}

#[test]
fn compare_requeue_answers_the_same_when_the_word_matches() {
    let mut g = parked(4);
    assert_eq!(answer(&mut g, 1, 2, Some(7)), 3);
    assert_eq!(g.waits, [(2, B), (3, B), (4, A)]);
    let mut g = parked(4);
    assert_eq!(answer(&mut g, 1, 2, Some(8)), -EAGAIN, "the word is 7, not 8");
    assert_eq!(g.waits.len(), 4, "nothing woken or moved");
}

#[test]
fn counts_past_the_waiters_answer_only_those_there() {
    let mut g = parked(2);
    assert_eq!(answer(&mut g, 1, 9, None), 2);
    let mut g = parked(3);
    assert_eq!(answer(&mut g, 0, 2, None), 2, "none woken, two moved");
    assert_eq!(g.waits, [(1, B), (2, B), (3, A)]);
    let mut g = parked(3);
    assert_eq!(answer(&mut g, 0, 0, None), 0);
    assert_eq!(g.waits.len(), 3);
}
