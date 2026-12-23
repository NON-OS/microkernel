// NONOS Operating System (AGPL-3.0-or-later)
//! A device interrupt handed to a capsule: its source is disabled before the
//! count a driver polls moves, enabled by the acknowledge, and sent again.

use crate::handlers::take_interrupt;
use crate::hardware::broker::irq::riscv64::{ack, hold, poll, release};
use crate::plic::{interrupted, line, reset, CALLS, WATCH};

const SOURCE: u32 = 33;
const PID: u32 = 7;

fn count(grant: u64) -> u64 {
    poll::poll(PID, grant).unwrap().seq
}

#[test]
fn a_source_is_masked_before_its_interrupt_is_counted() {
    let _turn = reset();
    let grant = hold(SOURCE, PID);
    *WATCH.lock().unwrap() = Some((PID, grant));
    line(SOURCE, true);
    take_interrupt();
    // What a driver polling on another hart sees at the moment of the mask.
    assert_eq!(*CALLS.lock().unwrap(), [("disable", SOURCE, 0)]);
    let polled = poll::poll(PID, grant).unwrap();
    assert_eq!((polled.seq, polled.overflow), (1, 0));
    ack::ack_grant(PID, grant).unwrap();
    assert_eq!(CALLS.lock().unwrap().last(), Some(&("enable", SOURCE, 1)));
    *WATCH.lock().unwrap() = None;
    release::unmap_grant(PID, grant).unwrap();
}

#[test]
fn a_source_is_sent_again_after_each_acknowledge() {
    let _turn = reset();
    let grant = hold(SOURCE, PID);
    for round in 0..3 {
        line(SOURCE, true);
        assert!(interrupted(), "never sent again, round {round}");
        while interrupted() {
            let before = count(grant);
            take_interrupt();
            assert_eq!(count(grant), before + 1);
            assert!(!interrupted(), "masked until the acknowledge");
            line(SOURCE, false);
            ack::ack_grant(PID, grant).unwrap();
        }
    }
    release::unmap_grant(PID, grant).unwrap();
}
