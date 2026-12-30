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

//! A lifecycle notification sent to a subscriber whose inbox is full, gone
//! or refusing (protocol/notify_send.rs, protocol/pending_notices.rs): tried
//! once, kept waiting for a full inbox in its order, the receiver dropped
//! for a gone one; never waited on in a loop.

use crate::protocol::notify_send::{sent, Sent, EBUSY};
use crate::protocol::pending_notices::{Notice, Pending};
use crate::protocol::{encode_notify, NOTIFY_KIND_FOCUSED, NOTIFY_KIND_OPENED, NOTIFY_LEN};

const ENOENT: i64 = -2;
const EPERM: i64 = -1;
const SHELL: u32 = 52;

fn notice(kind: u32, window: u32) -> Notice {
    let mut frame = [0u8; NOTIFY_LEN];
    encode_notify(&mut frame, kind, 40, window, 0, 0);
    Notice { to: SHELL, frame }
}

#[test]
fn what_a_send_answer_means() {
    assert_eq!(sent(0), Sent::Done);
    assert_eq!(sent(EBUSY), Sent::Again);
    assert_eq!(sent(ENOENT), Sent::Gone);
    assert_eq!(sent(EPERM), Sent::Gone);
}

/// The desktop shell, its inbox full of mirrored pointer motion as windows
/// open: the events wait for it in order, and the shell stays subscribed.
#[test]
fn a_full_inbox_keeps_its_notices_in_order_until_it_takes() {
    let mut p = Pending::new();
    let mut tries = 0;
    for w in 1..=3 {
        assert!(!p.send(notice(NOTIFY_KIND_OPENED, w), |_| {
            tries += 1;
            Sent::Again
        }));
    }
    assert_eq!(tries, 1, "behind the first, none is tried");
    let mut got = Vec::new();
    let _ = p.offer_again(
        |n| {
            got.push(u32::from_le_bytes([n.frame[16], n.frame[17], n.frame[18], n.frame[19]]));
            Sent::Done
        },
        &mut [0; 4],
    );
    assert_eq!(got, vec![1, 2, 3]);
    assert!(p.is_empty());
}

#[test]
fn only_the_latest_focus_waits_for_a_receiver() {
    let mut p = Pending::new();
    let _ = p.send(notice(NOTIFY_KIND_FOCUSED, 1), |_| Sent::Again);
    let _ = p.send(notice(NOTIFY_KIND_OPENED, 2), |_| Sent::Again);
    let _ = p.send(notice(NOTIFY_KIND_FOCUSED, 3), |_| Sent::Again);
    let mut got = Vec::new();
    let _ = p.offer_again(
        |n| {
            got.push((n.frame[8], n.frame[16]));
            Sent::Done
        },
        &mut [0; 4],
    );
    assert_eq!(got, vec![(NOTIFY_KIND_OPENED as u8, 2), (NOTIFY_KIND_FOCUSED as u8, 3)]);
}

#[test]
fn a_gone_or_refusing_inbox_drops_the_subscriber_at_once() {
    let mut p = Pending::new();
    assert!(p.send(notice(NOTIFY_KIND_OPENED, 1), |_| Sent::Gone));
    let _ = p.send(notice(NOTIFY_KIND_OPENED, 2), |_| Sent::Again);
    let mut gone = [0u32; 4];
    assert_eq!(p.offer_again(|_| Sent::Gone, &mut gone), 1);
    assert_eq!(gone[0], SHELL);
    assert!(p.is_empty());
}

#[test]
fn a_delivered_event_is_sent_once() {
    let mut p = Pending::new();
    let mut tries = 0;
    assert!(!p.send(notice(NOTIFY_KIND_OPENED, 1), |_| {
        tries += 1;
        Sent::Done
    }));
    assert_eq!(tries, 1);
    assert!(p.is_empty());
}
