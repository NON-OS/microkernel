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

//! A message, a burst and a failed write as the queue meets them.

use super::run::run;
use super::*;

#[test]
fn a_real_message_takes_a_cover_slot_and_moves_nothing() {
    // Same clocks: the departure times are identical to the last nanosecond
    // with and without a message; three drop covers became its three frames.
    let idle = run(LOW_RATE, 60 * SECOND, &[], 21, None, false);
    let active = run(LOW_RATE, 60 * SECOND, &[(SECOND, 3)], 21, None, false);
    let times = |r: &Run| r.gateway.left.iter().map(|e| e.0).collect::<Vec<_>>();
    assert_eq!(times(&idle), times(&active));
    let count = |r: &Run, f: fn(&Left) -> bool| r.gateway.left.iter().filter(|e| f(&e.1)).count();
    assert_eq!(count(&active, |l| matches!(l, Left::Real(0))), 3);
    assert_eq!(count(&idle, |l| *l == Left::Drop), count(&active, |l| *l == Left::Drop) + 3);
    assert_eq!(count(&idle, |l| *l == Left::Loop), count(&active, |l| *l == Left::Loop));
    assert_eq!(active.done.len(), 1, "done once, at its last frame");
    let last_real = active.gateway.left.iter().filter(|e| e.1 == Left::Real(0)).map(|e| e.0).max();
    assert_eq!(Some(active.done[0].1), last_real);
}

#[test]
fn a_burst_fills_the_queue_then_leaves_in_order() {
    let mut queue: Queue<u32> = Queue::new();
    let mut accepted = 0u32;
    while queue.push(job(accepted, 4)).is_ok() {
        accepted += 1;
    }
    assert_eq!(accepted as usize * 4, QUEUE_MAX_FRAMES, "refused once it held the most it may");
    // All at once at t=0, then the clock drains them one a send tick.
    let arrivals: Vec<(u64, usize)> = (0..accepted).map(|_| (0, 4)).collect();
    let r = run(LOW_RATE, 600 * SECOND, &arrivals, 31, None, false);
    let reals: Vec<u32> = r
        .gateway
        .left
        .iter()
        .filter_map(|e| if let Left::Real(id) = e.1 { Some(id) } else { None })
        .collect();
    assert_eq!(reals.len(), QUEUE_MAX_FRAMES);
    assert!(reals.windows(2).all(|w| w[0] <= w[1]), "jobs left in the order they came");
    let done: Vec<u32> = r.done.iter().map(|d| d.0).collect();
    assert_eq!(done, (0..accepted).collect::<Vec<_>>(), "each done once, in order");
    // While the queue held frames, no send tick carried a drop cover.
    let last_real = r.gateway.left.iter().rposition(|e| matches!(e.1, Left::Real(_))).unwrap_or(0);
    assert!(r.gateway.left[..last_real].iter().all(|e| e.1 != Left::Drop));
}

#[test]
fn a_failed_write_drops_the_queue_and_says_whose_it_was() {
    // Two jobs of three frames; the second real frame's write fails.
    let arrivals = [(0, 3), (0, 3)];
    let mut r = run(LOW_RATE, 60 * SECOND, &arrivals, 41, None, false);
    let first_real = r.gateway.left.iter().position(|e| matches!(e.1, Left::Real(_))).unwrap_or(0);
    r = run(LOW_RATE, 60 * SECOND, &arrivals, 41, Some(first_real + 1), false);
    let (dropped, owner) = r.failed.expect("the write failed");
    assert_eq!(dropped, vec![0, 1], "both jobs dropped, the failing one still queued");
    assert_eq!(owner, None);
    assert!(r.done.is_empty(), "no job is done that did not wholly leave");
    // A failure on a job's last frame names its owner, since it is no longer queued.
    let arrivals = [(0, 1), (0, 2)];
    let ok = run(LOW_RATE, 60 * SECOND, &arrivals, 42, None, false);
    let first_real = ok.gateway.left.iter().position(|e| matches!(e.1, Left::Real(_))).unwrap_or(0);
    let r = run(LOW_RATE, 60 * SECOND, &arrivals, 42, Some(first_real), false);
    let (dropped, owner) = r.failed.expect("the write failed");
    assert_eq!((dropped, owner), (vec![1], Some((7, 0))));
}

#[test]
fn with_no_cover_to_send_a_tick_passes_empty() {
    let r = run(LOW_RATE, 60 * SECOND, &[(SECOND, 2)], 51, None, true);
    assert!(r.gateway.left.iter().all(|e| matches!(e.1, Left::Real(_))));
    assert_eq!(r.gateway.left.len(), 2);
    assert!(r.empty_ticks > 100);
}
