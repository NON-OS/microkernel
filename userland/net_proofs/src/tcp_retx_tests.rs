// NONOS Operating System (AGPL-3.0-or-later)

//! The retransmit queue of net.tcp against RFC 9293 3.10.7.4 and RFC 6298
//! section 5: an ACK takes a segment off the queue only once every byte of it
//! is acknowledged, a FIN counts as one sequence number, the rule holds across
//! the wrap, and the one retransmission timer starts, restarts and stops as
//! RFC 6298 asks.

use crate::state::retx::{RetxQueue, RetxSeg};
use crate::tcp::FLAG_FIN;

fn seg_at(seq: u32, len: usize, flags: u8, sent_ms: u64) -> RetxSeg {
    RetxSeg { seq, flags, data: vec![0; len], sent_ms, xmits: 1 }
}

fn seg(seq: u32, len: usize, flags: u8) -> RetxSeg {
    seg_at(seq, len, flags, 0)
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
    assert_eq!(q.ack(1050, 0), 0, "half of the first");
    assert_eq!(front(&mut q), Some(1000));
    assert_eq!(q.ack(1100, 0), 1);
    assert_eq!(front(&mut q), Some(1100));
    assert_eq!(q.ack(1300, 0), 2);
    assert!(q.is_empty());
}

#[test]
fn an_ack_below_the_queue_takes_nothing() {
    let mut q = queue(&[(1000, 100, 0)]);
    assert_eq!(q.ack(999, 0), 0);
    assert_eq!(q.ack(1000, 0), 0, "SND.UNA at the first byte acknowledges none of it");
    assert_eq!(front(&mut q), Some(1000));
}

#[test]
fn a_fin_counts_as_one_sequence_number() {
    let mut q = queue(&[(1000, 10, FLAG_FIN)]);
    assert_eq!(q.ack(1010, 0), 0, "the data but not the FIN");
    assert_eq!(q.ack(1011, 0), 1);
    let mut bare = queue(&[(2000, 0, FLAG_FIN)]);
    assert_eq!(bare.ack(2000, 0), 0);
    assert_eq!(bare.ack(2001, 0), 1, "a FIN alone");
}

#[test]
fn the_queue_drains_across_the_sequence_wrap() {
    let start = u32::MAX - 49;
    let mut q = queue(&[(start, 100, 0), (start.wrapping_add(100), 100, 0)]);
    assert_eq!(q.ack(10, 0), 0, "inside the first, past the wrap");
    assert_eq!(q.ack(50, 0), 1);
    assert_eq!(q.ack(150, 0), 1);
    assert!(q.is_empty());
}

const RTO: u64 = 1_000;

#[test]
fn the_first_send_starts_the_timer_and_a_later_one_leaves_it() {
    let mut q = RetxQueue::new();
    assert!(!q.due(u64::MAX, RTO), "no timer while nothing is outstanding");
    q.push(seg_at(1000, 100, 0, 100));
    q.push(seg_at(1100, 100, 0, 900));
    assert!(!q.due(100 + RTO - 1, RTO));
    assert!(q.due(100 + RTO, RTO), "timed from the first send, RFC 6298 5.1");
}

#[test]
fn an_ack_of_new_data_restarts_the_timer() {
    let mut q = queue(&[(1000, 100, 0), (1100, 100, 0)]);
    assert_eq!(q.ack(1100, 500), 1);
    assert!(!q.due(RTO, RTO), "not from the send of the segment left, RFC 6298 5.3");
    assert!(q.due(500 + RTO, RTO));
    assert_eq!(q.ack(1100, 900), 0, "an ACK of nothing new restarts nothing");
    assert!(q.due(500 + RTO, RTO));
}

#[test]
fn the_timer_stops_once_everything_is_acknowledged() {
    let mut q = queue(&[(1000, 100, 0)]);
    assert_eq!(q.ack(1100, 500), 1);
    assert!(!q.due(u64::MAX, RTO), "RFC 6298 5.2");
    q.restart(600);
    assert!(!q.due(u64::MAX, RTO), "an empty queue keeps no timer");
}

#[test]
fn an_expiry_starts_the_timer_again_from_the_resend() {
    let mut q = queue(&[(1000, 100, 0)]);
    assert!(q.due(RTO, RTO));
    q.restart(RTO);
    assert!(!q.due(2 * RTO - 1, RTO), "RFC 6298 5.6");
    assert!(q.due(2 * RTO, RTO));
}
