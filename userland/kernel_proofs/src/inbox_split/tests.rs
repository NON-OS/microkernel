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

use super::first::put_first;
use std::cell::RefCell;
use std::collections::VecDeque;

const TAKE: &str = include_str!("../../../../src/ipc/nonos_inbox/take.rs");

/// `put_first` on a queue of `cap` slots holding `behind`, with `first`.
fn rotate(cap: usize, behind: &[u32], first: u32) -> (Vec<u32>, Vec<u32>) {
    let q = RefCell::new(behind.iter().copied().collect::<VecDeque<u32>>());
    let lost = RefCell::new(Vec::new());
    let n = q.borrow().len();
    put_first(
        n,
        first,
        || q.borrow_mut().pop_front(),
        |m| {
            let mut q = q.borrow_mut();
            if q.len() >= cap {
                return Err(m);
            }
            q.push_back(m);
            Ok(())
        },
        |m| lost.borrow_mut().push(m),
    );
    (q.into_inner().into(), lost.into_inner())
}

/// The body of `take_front`, up to the helper below it.
fn take_front() -> &'static str {
    let at = TAKE.find("pub fn take_front(").expect("take_front in take.rs");
    let end = TAKE[at..].find("\n}\n").expect("end of take_front");
    &TAKE[at..at + end]
}

#[test]
fn the_remainder_goes_first_and_the_rest_keep_their_order() {
    for n in 0..40u32 {
        let behind: Vec<u32> = (1..=n).collect();
        let (q, lost) = rotate(n as usize + 1, &behind, 0);
        assert_eq!(q, (0..=n).collect::<Vec<u32>>(), "{n} behind");
        assert!(lost.is_empty());
    }
}

#[test]
fn a_full_queue_loses_only_what_it_refuses_and_hands_it_to_be_zeroed() {
    // A queue at its count already refuses the remainder; what was behind
    // stays, in order, and the remainder is handed to be zeroed.
    let (q, lost) = rotate(3, &[1, 2, 3], 0);
    assert_eq!(q, vec![1, 2, 3]);
    assert_eq!(lost, vec![0]);
}

#[test]
fn the_head_is_the_message_own_bytes_cut_after_its_tail_is_zeroed() {
    let f = take_front();
    let built = f.find("IpcMessage::with_timestamp(").expect("the remainder is built");
    let zero = f.find("secure_zero(&mut msg.data[max..])").expect("the tail is zeroed");
    let cut = f.find("msg.data.truncate(max)").expect("the head is cut to max");
    let head =
        f.find("let head = core::mem::take(&mut msg.data)").expect("the head is the message own");
    assert!(built < zero, "the tail zeroed before the remainder is copied from it");
    assert!(zero < cut && cut < head, "the head cut before the tail is zeroed");
}

#[test]
fn a_split_asks_the_heap_for_nothing_it_cannot_refuse() {
    let f = take_front();
    for infallible in [".to_vec()", "Vec::new()", "Vec::with_capacity(", ".push(", "vec!["] {
        assert!(!f.contains(infallible), "take_front allocates through {infallible}");
    }
    assert!(f.contains("first::put_first("), "the queue is put back in place");
    assert!(f.contains("inbox.len(),"), "rotated by what is behind the remainder");
}

#[test]
fn a_remainder_the_heap_refused_leaves_the_queue_untouched() {
    let f = take_front();
    let refused = f.find("let Ok(rest) = rest else {").expect("a refused remainder");
    let put = f.find("first::put_first(").expect("the put back");
    let tail = &f[refused..put];
    assert!(tail.contains("return Some(head);"), "a refused remainder returns before the rotation");
    assert!(
        !tail.contains("dequeue"),
        "nothing behind is taken out when the remainder was refused"
    );
}
