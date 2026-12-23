// NONOS Operating System (AGPL-3.0-or-later)
//! A device interrupt handed to a capsule: its source is disabled before the
//! count a driver polls moves, and enabled again by the acknowledge.

use crate::arch::riscv64::plic::{CALLS, WATCH};
use crate::hardware::broker::irq::riscv64::{ack, deliver, hold, poll};

const SOURCE: u32 = 33;
const PID: u32 = 7;

#[test]
fn a_source_is_masked_before_its_interrupt_is_counted() {
    let grant = hold(SOURCE, PID);
    *WATCH.lock().unwrap() = Some((PID, grant));
    deliver(SOURCE);
    // What a driver polling on another hart sees at the moment of the mask.
    assert_eq!(*CALLS.lock().unwrap(), [("disable", SOURCE, 0)]);
    let polled = poll::poll(PID, grant).unwrap();
    assert_eq!((polled.seq, polled.overflow), (1, 0));
    ack::ack_grant(PID, grant).unwrap();
    assert_eq!(CALLS.lock().unwrap().last(), Some(&("enable", SOURCE, 1)));
}
