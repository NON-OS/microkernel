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
//! A full queue of notices makes room by taking down the oldest one up,
//! never a newer one, and the panel lists them in the order they came. A
//! notice that left early made a gap at the front of the queue, and the
//! next one put up took that gap: it was then listed above older notices
//! and was the first a full queue took down.

use crate::toast_state::toast::{UptimeMs, TOAST_LIFETIME_MS};
use crate::toast_state::toasts::{ToastQueue, MAX_TOASTS};
use crate::toast_state::NotifyLevel;

fn said(q: &ToastQueue) -> Vec<&[u8]> {
    q.iter_live().map(|t| &t.text[..t.len]).collect()
}

#[test]
fn a_full_queue_takes_down_the_oldest_after_one_left_early() {
    assert_eq!(MAX_TOASTS, 3, "the walk below fills a queue of three");
    let mut q = ToastQueue::new();
    let late = TOAST_LIFETIME_MS - 1;
    q.push(b"Files opened", NotifyLevel::Info, UptimeMs(0));
    q.push(b"Terminal opened", NotifyLevel::Info, UptimeMs(late));
    q.push(b"Editor opened", NotifyLevel::Info, UptimeMs(late));
    // "Files opened" leaves, then two more come.
    let now = UptimeMs(TOAST_LIFETIME_MS);
    q.push(b"Calculator opened", NotifyLevel::Info, now);
    assert_eq!(said(&q), [&b"Terminal opened"[..], b"Editor opened", b"Calculator opened"]);
    q.push(b"Clock opened", NotifyLevel::Info, now);
    assert_eq!(said(&q), [&b"Editor opened"[..], b"Calculator opened", b"Clock opened"]);
}

#[test]
fn notices_are_listed_in_the_order_they_came_through_every_leaving() {
    // Each second a notice comes; every one leaves at its own time. At each
    // step the panel lists those up, oldest first, and a full queue has
    // dropped only ones older than all it holds.
    let mut q = ToastQueue::new();
    let texts: Vec<Vec<u8>> = (0..40).map(|i| format!("notice {i:02}").into_bytes()).collect();
    for (i, text) in texts.iter().enumerate() {
        let now = UptimeMs(i as i64 * TOAST_LIFETIME_MS / 5);
        q.push(text, NotifyLevel::Info, now);
        let up = said(&q);
        assert!(up.windows(2).all(|p| p[0] < p[1]), "step {i}: out of order: {up:?}");
        assert_eq!(up.last().copied(), Some(&text[..]), "step {i}: the newest is not last");
        let first = texts.iter().position(|t| t[..] == *up[0]).unwrap();
        let alive = (0..=i).filter(|&j| (i - j) as i64 * TOAST_LIFETIME_MS / 5 < TOAST_LIFETIME_MS);
        let expect: Vec<usize> =
            alive.collect::<Vec<_>>().into_iter().rev().take(MAX_TOASTS).collect();
        assert_eq!(first, *expect.last().unwrap(), "step {i}: a newer notice was dropped first");
    }
}
