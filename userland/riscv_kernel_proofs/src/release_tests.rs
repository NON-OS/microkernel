// NONOS Operating System (AGPL-3.0-or-later)
//! A source let go of on one hart while another has claimed its interrupt:
//! it is closed there, no hart halts, and the next holder is served.

use crate::handlers::take_interrupt;
use crate::hardware::broker::irq::riscv64::{hold, poll, release};
use crate::plic::{interrupted, line, on_hart, reset, AFTER_CLAIM};
use crate::sys::serial::SAID;

const SOURCE: u32 = 34;
const PID: u32 = 8;
const NEXT: u32 = 9;

fn let_go() {
    assert_eq!(release::release_all_for_pid(PID), 1);
}

#[test]
fn a_source_let_go_of_while_it_is_claimed_is_closed_and_said_once() {
    let _turn = reset();
    for _ in 0..2 {
        hold(SOURCE, PID);
        line(SOURCE, true);
        *AFTER_CLAIM.lock().unwrap() = Some(let_go);
        take_interrupt();
        assert!(!interrupted(), "left enabled, it would interrupt for ever");
    }
    let said = "[PLIC] an interrupt with no handler is closed: 34";
    assert_eq!(*SAID.lock().unwrap(), [said]);
}

#[test]
fn the_next_holder_is_sent_the_interrupt_the_last_one_left() {
    let _turn = reset();
    hold(SOURCE, PID);
    line(SOURCE, true);
    *AFTER_CLAIM.lock().unwrap() = Some(let_go);
    take_interrupt();
    let grant = on_hart(1, || hold(SOURCE, NEXT));
    assert!(on_hart(1, interrupted) && !interrupted());
    on_hart(1, take_interrupt);
    assert_eq!(poll::poll(NEXT, grant).unwrap().seq, 1);
    release::unmap_grant(NEXT, grant).unwrap();
}
