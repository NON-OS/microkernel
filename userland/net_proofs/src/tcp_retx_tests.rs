// NONOS Operating System (AGPL-3.0-or-later)

//! The retransmit queue of net.tcp against RFC 9293 3.10.7.4: an ACK takes a
//! segment off the queue only once every byte of it is acknowledged, a FIN
//! counts as one sequence number, and the rule holds across the wrap of the
//! sequence space.

use crate::state::retx::{RetxQueue, RetxSeg};
use crate::tcp::FLAG_FIN;

fn seg(seq: u32, len: usize, flags: u8) -> RetxSeg {
    RetxSeg { seq, flags, data: vec![0; len], sent_ms: 0, xmits: 1 }
}

fn queue(segs: &[(u32, usize, u8)]) -> RetxQueue {
    let mut q = RetxQueue::new();
    segs.iter().for_each(|&(s, l, f)| q.push(seg(s, l, f)));
    q
}

fn front(q: &mut RetxQueue) -> Option<u32> {
    q.oldest_mut().map(|s| s.seq)
}

#[test]
fn only_wholly_acknowledged_segments_leave_the_queue() {
    let mut q = queue(&[(1000, 100, 0), (1100, 100, 0), (1200, 100, 0)]);
    assert_eq!(q.ack(1050), 0, "half of the first");
    assert_eq!(front(&mut q), Some(1000));
    assert_eq!(q.ack(1100), 1);
    assert_eq!(front(&mut q), Some(1100));
    assert_eq!(q.ack(1300), 2);
    assert!(q.is_empty());
}

#[test]
fn an_ack_below_the_queue_takes_nothing() {
    let mut q = queue(&[(1000, 100, 0)]);
    assert_eq!(q.ack(999), 0);
    assert_eq!(q.ack(1000), 0, "SND.UNA at the first byte acknowledges none of it");
    assert_eq!(front(&mut q), Some(1000));
}

#[test]
fn a_fin_counts_as_one_sequence_number() {
    let mut q = queue(&[(1000, 10, FLAG_FIN)]);
    assert_eq!(q.ack(1010), 0, "the data but not the FIN");
    assert_eq!(q.ack(1011), 1);
    let mut bare = queue(&[(2000, 0, FLAG_FIN)]);
    assert_eq!(bare.ack(2000), 0);
    assert_eq!(bare.ack(2001), 1, "a FIN alone");
}

#[test]
fn the_queue_drains_across_the_sequence_wrap() {
    let start = u32::MAX - 49;
    let mut q = queue(&[(start, 100, 0), (start.wrapping_add(100), 100, 0)]);
    assert_eq!(q.ack(10), 0, "inside the first, past the wrap");
    assert_eq!(q.ack(50), 1);
    assert_eq!(q.ack(150), 1);
    assert!(q.is_empty());
}
