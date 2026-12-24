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

//! A read whose answer never reached the reader leaves its bytes queued: a
//! reader that gave up waiting gets them on its next read. Before, a read
//! took the message off the queue and then answered, so an answer the
//! kernel dropped took the message with it, and the stream had a hole the
//! far end would never fill.

use crate::state::rx_queue::RxQueue;

const RECV: &str = include_str!("../../capsule_net_nym/src/server/handlers/recv.rs");
const BATCH: &str = include_str!("../../capsule_net_nym/src/server/handlers/recv_batch.rs");

fn queue(msgs: &[&[u8]]) -> RxQueue {
    let mut q = RxQueue::new();
    for m in msgs {
        assert!(q.push(m.to_vec()));
    }
    q
}

/// Every byte left, read whole message by whole message.
fn drain(q: &mut RxQueue) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while let Some(m) = q.take(usize::MAX) {
        out.push(m);
    }
    out
}

#[test]
fn a_whole_message_put_back_is_read_again_first() {
    let mut q = queue(&[b"one", b"two"]);
    let p = q.take_part(64).expect("one");
    q.put_back(p.bytes, p.cont, p.more);
    assert_eq!(drain(&mut q), vec![b"one".to_vec(), b"two".to_vec()]);
}

#[test]
fn the_front_of_a_long_message_put_back_rejoins_its_rest() {
    let mut q = queue(&[b"abcdefgh", b"next"]);
    let p = q.take_part(3).expect("front");
    assert!(p.more);
    q.put_back(p.bytes, p.cont, p.more);
    let again = q.take_part(64).expect("whole again");
    assert_eq!((again.bytes, again.cont, again.more), (b"abcdefgh".to_vec(), false, false));
    assert_eq!(q.bytes(), 4);
}

#[test]
fn a_batch_put_back_is_read_again_in_order() {
    let mut q = queue(&[b"first", b"second", b"a long third message"]);
    let before = q.bytes();
    let mut out = vec![0u8; 5 + 5 + 5 + 6 + 5 + 4];
    let written = q.fill_records(&mut out);
    assert!(written > 0);
    q.put_back_records(&out[..written]);
    assert_eq!(q.bytes(), before, "every byte back");
    assert_eq!(
        drain(&mut q),
        vec![b"first".to_vec(), b"second".to_vec(), b"a long third message".to_vec()]
    );
}

#[test]
fn both_reads_put_back_what_an_undelivered_answer_carried() {
    for (src, put) in [(RECV, "s.put_back(part.bytes"), (BATCH, "s.put_back_records(records)")] {
        let answer = src.find("if !respond_to(current(),").expect("answered by its request");
        let back = src[answer..].find(put).expect("put back when not delivered") + answer;
        assert!(src[answer..back].lines().count() < 7, "right after the answer");
        assert!(!src.contains("s.take(room)"), "no read takes for good before answering");
    }
}
