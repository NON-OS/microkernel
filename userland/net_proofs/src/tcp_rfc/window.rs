// NONOS Operating System (AGPL-3.0-or-later)

//! The send side of net.tcp against RFC 9293: the segment size a peer is
//! sent from the MSS its SYN announced (3.7.1), when a segment updates the
//! send window (3.10.7.4), and how much may be sent with bytes in flight,
//! across the wrap of the sequence space.

use crate::tcp::send_mss::send_mss;
use crate::tcp::window::{should_update, usable};
use crate::tcp::MSS;

#[test]
fn the_copied_segment_size_is_the_capsule_one() {
    let src = include_str!("../../../capsule_net_tcp/src/protocol/limits.rs");
    let line = src.lines().find(|l| l.starts_with("pub const SEGMENT_PAYLOAD_MAX: usize = "));
    let shipped = line.and_then(|l| l.rsplit(' ').next()).map(|v| v.trim_end_matches(';'));
    assert_eq!(shipped, Some(MSS.to_string().as_str()));
}

#[test]
fn a_peer_that_announces_no_mss_is_sent_536() {
    assert_eq!(send_mss(None), 536, "RFC 9293 3.7.1: 576 less 40");
}

#[test]
fn an_announced_mss_is_kept_between_floor_and_the_stack_size() {
    for (announced, sent) in [(0, 88), (1, 88), (88, 88), (536, 536), (1000, 1000), (1460, 1460)] {
        assert_eq!(send_mss(Some(announced)), sent, "{announced}");
    }
    for announced in [1461, 9000, u16::MAX] {
        assert_eq!(send_mss(Some(announced)), MSS as u16, "{announced}: not past what is built");
    }
}

#[test]
fn a_newer_segment_or_a_newer_ack_updates_the_window() {
    // SND.WL1 < SEG.SEQ, or SND.WL1 = SEG.SEQ and SND.WL2 =< SEG.ACK.
    assert!(should_update(100, 500, 101, 0, 400));
    assert!(should_update(100, 500, 100, 0, 500));
    assert!(should_update(100, 500, 100, 0, 501));
    assert!(!should_update(100, 500, 100, 0, 499), "an older ACK on the same segment");
    assert!(!should_update(100, 500, 99, 0, 900), "an older segment");
}

#[test]
fn the_window_update_holds_across_the_sequence_wrap() {
    let wl1 = u32::MAX - 10;
    assert!(should_update(wl1, 0, 5, 0, 0), "past the wrap is newer");
    assert!(!should_update(5, 0, wl1, 0, 0), "before the wrap is older");
    assert!(should_update(wl1, u32::MAX - 1, wl1, 0, 3), "an ACK past the wrap");
}

#[test]
fn the_usable_window_is_the_lesser_window_less_what_is_in_flight() {
    assert_eq!(usable(1000, 1000, 8000, 4000), 4000, "the congestion window binds");
    assert_eq!(usable(1000, 1000, 3000, 4000), 3000, "the peer window binds");
    assert_eq!(usable(1000, 2500, 3000, 4000), 1500);
    assert_eq!(usable(1000, 5000, 3000, 4000), 0, "more in flight than allowed sends nothing");
    assert_eq!(usable(1000, 1000, 0, 4000), 0, "a closed window sends nothing");
    assert_eq!(usable(u32::MAX - 15, 16, 3000, 4000), 3000 - 32, "in flight across the wrap");
}
