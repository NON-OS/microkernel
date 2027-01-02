// NONOS Operating System (AGPL-3.0-or-later)
//! Every core of an M5 is sent a fast IPI once all are up. One that none
//! reaches is named once, though its tick finds what was sent, and the wait
//! for it ends.

use crate::arch::aarch64::interrupt_controller::say_reached;
use crate::bring_up_tests::{boot, served, until, M5};
use crate::cores::Answer;
use crate::sys::serial::SAID;

fn said() -> Vec<String> {
    let mut said = SAID.lock().unwrap().clone();
    said.retain(|line| line.starts_with("[AIC]"));
    said
}

#[test]
fn every_core_takes_the_ipi_it_is_asked_for() {
    for first in [0x0, 0x1_0102] {
        let _turn = boot(first, &[]);
        say_reached(1);
        assert_eq!(said(), ["[AIC] 9 of 9 other cores take a fast IPI"]);
        // A core says it is reached before it has written down what it served.
        until("the IPI is served on every other core", || {
            M5.iter().all(|&a| a == first || served(a, 1) > 0)
        });
        assert!(M5.iter().all(|&a| a == first || served(a, 1) == 1));
    }
}

#[test]
fn a_core_no_ipi_reaches_is_named_and_one_left_out_is_not_asked() {
    let odd = [(0x1, Answer::Never), (0x3, Answer::Deaf), (0x1_0102, Answer::Deaf)];
    let _turn = boot(0x0, &odd);
    say_reached(1);
    let want = ["[AIC] cpu 3 takes no fast IPI", "[AIC] cpu 8 takes no fast IPI"];
    assert_eq!(said()[..2], want);
    assert_eq!(said()[2..], ["[AIC] 6 of 8 other cores take a fast IPI"]);
    // Waited for, as the word it waits in is of the kernel, not of this machine.
    until("the tick finds it", || [0x3, 0x1_0102].iter().all(|&a| served(a, 1) == 1));
}
