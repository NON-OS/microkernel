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
//! The panel lists notices in the order they came, and a full one takes
//! none down: the next waits and goes up when the oldest up leaves. A
//! notice that left early made a gap at the front of the queue, and the
//! next one put up took that gap: it was then listed above older notices.
//! A full queue used to take down its oldest to make room, and a burst of
//! notices showed its last three, the rest never drawn.

use std::collections::BTreeSet;

use crate::toast_state::toast::{UptimeMs, TOAST_LIFETIME_MS};
use crate::toast_state::toasts::{ToastQueue, MAX_TOASTS};
use crate::toast_state::NotifyLevel;

fn said(q: &ToastQueue) -> Vec<&[u8]> {
    q.iter_live().map(|t| &t.text[..t.len]).collect()
}

#[test]
fn a_full_panel_keeps_its_notices_and_the_next_waits_its_turn() {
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
    assert_eq!(said(&q), [&b"Terminal opened"[..], b"Editor opened", b"Calculator opened"]);
    assert_eq!(q.waiting(), 1, "Clock waits");
    // "Terminal opened" and "Editor opened" leave together; "Clock opened"
    // goes up for its whole time, after the one that came before it.
    let later = UptimeMs(late + TOAST_LIFETIME_MS);
    q.expire(later);
    assert_eq!(said(&q), [&b"Calculator opened"[..], b"Clock opened"]);
    let clock = q.iter_live().last().map(|t| t.expires_at_ms);
    assert_eq!(clock, Some(later.0 + TOAST_LIFETIME_MS), "up from when it went up");
}

#[test]
fn notices_are_listed_in_the_order_they_came_and_every_one_is_shown() {
    // A notice comes every fifth of a lifetime, faster than three places
    // let them go, so some wait. At each step the panel lists those up,
    // oldest first, and once the notices stop, each has been up in turn.
    let mut q = ToastQueue::new();
    let texts: Vec<Vec<u8>> = (0..40).map(|i| format!("notice {i:02}").into_bytes()).collect();
    let mut shown = BTreeSet::new();
    let mut seen = |q: &ToastQueue, step: usize| {
        let up = said(q);
        assert!(up.windows(2).all(|p| p[0] < p[1]), "step {step}: out of order: {up:?}");
        assert!(up.len() <= MAX_TOASTS);
        shown.extend(up.into_iter().map(<[u8]>::to_vec));
    };
    let mut step = 0;
    for (i, text) in texts.iter().enumerate() {
        q.push(text, NotifyLevel::Info, UptimeMs(i as i64 * TOAST_LIFETIME_MS / 5));
        seen(&q, step);
        step += 1;
    }
    let mut now = 40 * TOAST_LIFETIME_MS / 5;
    while !q.is_empty() {
        now += TOAST_LIFETIME_MS / 5;
        q.expire(UptimeMs(now));
        seen(&q, step);
        step += 1;
    }
    let all: BTreeSet<Vec<u8>> = texts.into_iter().collect();
    assert_eq!(shown, all, "every notice was up");
    assert_eq!(q.waiting(), 0);
}
