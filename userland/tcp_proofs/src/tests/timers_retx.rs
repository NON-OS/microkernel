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

//! net.tcp's connection timers and its retransmission queue, apart from any
//! connection. A timer re-armed keeps one deadline, each kind and handle its
//! own, and fires once. The retransmission timer (RFC 6298 5.1 to 5.3) runs
//! from the first unacknowledged send, restarts on an ACK of new data, stops
//! once nothing is outstanding, and a FIN is acknowledged only past itself.

use crate::state::{RetxQueue, RetxSeg, TimerKind, Timers};
use crate::tcp::FLAG_FIN;

fn seg(seq: u32, flags: u8, len: usize, sent_ms: u64) -> RetxSeg {
    RetxSeg { seq, flags, data: vec![0; len], sent_ms, xmits: 1 }
}

#[test]
fn each_timer_keeps_one_deadline_and_fires_once() {
    let mut t = Timers::new();
    t.arm(1, TimerKind::TimeWait, 100);
    t.arm(1, TimerKind::TimeWait, 200);
    t.arm(1, TimerKind::HalfOpen, 50);
    t.arm(2, TimerKind::TimeWait, 300);
    assert_eq!(t.deadline_of(1, TimerKind::TimeWait), Some(200), "re-armed");
    assert_eq!(t.deadline_of(1, TimerKind::HalfOpen), Some(50), "its own kind");
    assert_eq!(t.next_deadline(), Some(50));
    t.cancel_all(1);
    assert_eq!(t.deadline_of(2, TimerKind::TimeWait), Some(300), "another handle's");
    assert_eq!(t.drain_due(300).len(), 1);
    assert!(t.drain_due(300).is_empty() && t.is_empty(), "fired once");
}

#[test]
fn the_retransmission_timer_runs_from_the_first_unacknowledged_send() {
    let mut q = RetxQueue::new();
    q.restart(5);
    assert!(!q.due(u64::MAX, 1), "nothing outstanding, no timer");
    q.push(seg(0, 0, 10, 0));
    q.push(seg(10, 0, 10, 500));
    assert!(q.due(1000, 1000), "from the first send, not the latest");
    assert_eq!(q.ack(10, 800), 1);
    assert!(!q.due(1500, 1000), "an ACK of new data restarts it");
    assert_eq!(q.ack(20, 900), 1);
    assert!(!q.due(u64::MAX, 1), "nothing outstanding, stopped");
}

#[test]
fn a_fin_is_acknowledged_only_past_itself() {
    let mut q = RetxQueue::new();
    q.push(seg(10, FLAG_FIN, 0, 0));
    assert_eq!(q.ack(10, 1), 0);
    assert_eq!(q.ack(11, 1), 1);
}
