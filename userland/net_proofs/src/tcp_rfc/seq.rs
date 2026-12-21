// NONOS Operating System (AGPL-3.0-or-later)

//! The receive side of net.tcp against RFC 9293: the segment acceptability
//! test of 3.10.7.4, its four cases by segment length and receive window,
//! at the edges of the window and across the wrap of the sequence space, and
//! the modular comparisons it rests on (3.4).

use crate::tcp::seq::{acceptable, between, gt, leq, lt};

const NXT: u32 = 1000;

#[test]
fn an_empty_segment_on_a_closed_window_is_taken_only_at_rcv_nxt() {
    assert!(acceptable(NXT, 0, NXT, 0));
    assert!(!acceptable(NXT + 1, 0, NXT, 0));
    assert!(!acceptable(NXT - 1, 0, NXT, 0));
}

#[test]
fn an_empty_segment_on_an_open_window_is_taken_inside_it() {
    assert!(acceptable(NXT, 0, NXT, 100));
    assert!(acceptable(NXT + 99, 0, NXT, 100), "the last octet of the window");
    assert!(!acceptable(NXT + 100, 0, NXT, 100), "one past it");
    assert!(!acceptable(NXT - 1, 0, NXT, 100), "already received");
}

#[test]
fn data_on_a_closed_window_is_never_taken() {
    for seq in [NXT - 1, NXT, NXT + 1] {
        assert!(!acceptable(seq, 1, NXT, 0), "{seq}");
    }
}

#[test]
fn data_is_taken_when_its_first_or_last_octet_is_inside_the_window() {
    assert!(acceptable(NXT, 10, NXT, 100));
    assert!(acceptable(NXT + 95, 10, NXT, 100), "the first octet in, the last past the window");
    assert!(acceptable(NXT - 5, 10, NXT, 100), "the first octet old, the last in");
    assert!(!acceptable(NXT - 10, 10, NXT, 100), "every octet already received");
    assert!(!acceptable(NXT + 100, 10, NXT, 100), "every octet past the window");
}

#[test]
fn acceptability_holds_across_the_sequence_wrap() {
    let nxt = u32::MAX - 49;
    assert!(acceptable(nxt, 10, nxt, 100));
    assert!(acceptable(10, 10, nxt, 100), "inside the window, past the wrap");
    assert!(!acceptable(50, 1, nxt, 100), "one past the window, past the wrap");
    assert!(acceptable(u32::MAX - 54, 10, nxt, 100), "old first octet, last in, across");
    assert!(acceptable(49, 0, nxt, 100), "an empty segment at the last octet, across");
}

#[test]
fn the_comparisons_are_modular_and_consistent() {
    let mut s = 0x9293_0034u32;
    for _ in 0..100_000 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let a = s;
        let d = (s >> 1) % (1 << 30) + 1;
        let b = a.wrapping_add(d);
        assert!(lt(a, b) && !lt(b, a) && gt(b, a), "{a} {b}");
        assert!(leq(a, a) && !lt(a, a));
        assert!(between(a, a, b) && !between(b, a, b), "half-open");
    }
}
