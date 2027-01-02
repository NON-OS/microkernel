// NONOS Operating System (AGPL-3.0-or-later)
//! One CPU against the boot CPU on its place in the roll: exactly one of
//! them has it, and what a CPU announces is there before it counts as up.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Barrier;

use crate::arch::aarch64::boot::multicore::roll::Roll;

#[test]
fn a_cpu_is_up_or_left_out_never_both() {
    for _ in 0..2_000 {
        let (roll, start, announced) = (Roll::<2>::new(), Barrier::new(2), AtomicBool::new(false));
        let (joined, left) = std::thread::scope(|s| {
            let cpu = s.spawn(|| {
                start.wait();
                roll.check_in(1, || announced.store(true, Ordering::Relaxed))
            });
            start.wait();
            let left = roll.leave_out(1);
            while !roll.is_settled(1) {
                std::hint::spin_loop();
            }
            assert_eq!(announced.load(Ordering::Relaxed), !left, "announced before it is up");
            (cpu.join().unwrap(), left)
        });
        assert_ne!(joined, left);
        assert_eq!((roll.is_left_out(1), roll.up()), (left, u32::from(joined)));
    }
}

#[test]
fn a_cpu_that_is_checking_in_is_neither_left_out_nor_settled() {
    let roll = Roll::<2>::new();
    assert!(roll.check_in(1, || {
        assert!(!roll.leave_out(1) && !roll.is_settled(1));
        assert_eq!(roll.up(), 0);
    }));
    assert!(!roll.leave_out(1) && !roll.check_in(1, || panic!("twice")));
}

#[test]
fn a_cpu_given_up_while_it_checks_in_is_not_up() {
    let roll = Roll::<2>::new();
    assert!(!roll.give_up(1), "it has not begun");
    assert!(!roll.check_in(1, || assert!(roll.give_up(1) && !roll.give_up(1))));
    assert_eq!((roll.is_settled(1), roll.is_left_out(1), roll.up()), (true, true, 0));
    let roll = Roll::<2>::new();
    assert!(roll.check_in(1, || {}) && !roll.give_up(1) && !roll.give_up(2));
    assert_eq!(roll.up(), 1);
}

#[test]
fn a_place_past_the_roll_has_no_cpu() {
    let roll = Roll::<2>::new();
    assert!(!roll.check_in(2, || panic!("announced")) && !roll.leave_out(2));
    assert!(roll.is_settled(2) && !roll.is_left_out(2));
}
