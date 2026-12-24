// NONOS Operating System (AGPL-3.0-or-later)
//! When a caller's share of kept answers is full, a stream that closed
//! gives up its entry first. Before, the oldest went whatever it was, so
//! the closes of finished streams could push out the answer a live stream
//! had missed and would ask for again, and its bytes were lost or sent
//! twice.

use std::cell::Cell;

use crate::kept::answer;
use crate::reply::{STREAM_CLOSED, STREAM_OPEN};
use crate::who::{who, STREAMS_PER_CALLER};

/// Answer `pid`'s stream `stream` once, its tunnel open or closed.
fn answered(pid: u32, stream: u32, marker: u8) {
    let _ = answer(who(pid, stream), 1, b"x", |_, _| vec![marker]);
}

/// Whether asking `stream` again had to reach the far end: its answer was
/// not kept.
fn lost(pid: u32, stream: u32) -> bool {
    let carried = Cell::new(false);
    let _ = answer(who(pid, stream), 1, b"x", |_, _| {
        carried.set(true);
        vec![STREAM_OPEN]
    });
    carried.get()
}

#[test]
fn a_closed_streams_entry_goes_before_a_live_ones() {
    let pid = 83_001;
    answered(pid, 1, STREAM_OPEN);
    answered(pid, 2, STREAM_CLOSED);
    for stream in 3..=STREAMS_PER_CALLER as u32 {
        answered(pid, stream, STREAM_OPEN);
    }
    answered(pid, 100, STREAM_OPEN);
    assert!(!lost(pid, 1), "the oldest live stream still has its answer");
    assert!(lost(pid, 2), "the closed stream gave up its entry");
}

#[test]
fn with_no_stream_closed_the_oldest_still_goes() {
    let pid = 83_002;
    for stream in 1..=STREAMS_PER_CALLER as u32 {
        answered(pid, stream, STREAM_OPEN);
    }
    answered(pid, 100, STREAM_OPEN);
    assert!(lost(pid, 1), "the bound holds");
}
