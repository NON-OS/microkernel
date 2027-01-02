// NONOS Operating System (AGPL-3.0-or-later)
//! When the count of accesses that ran again reaches the log. Every CPU adds to
//! the one sum, so each test here runs again in a process of its own.

use std::process::Command;

use crate::arch::aarch64::exceptions::{is_over, say_run_again, ExceptionFrame};
use crate::arch::aarch64::timer::preemption::tick;
use crate::sys::serial::SAID;
use crate::walker::CPU;

const ALONE: &str = "SHOOTDOWN_PROOFS_ALONE";

/// Run `body` in a process in which the test `name` is the only one.
fn alone(name: &str, body: fn()) {
    if std::env::var_os(ALONE).is_some() {
        return body();
    }
    let name = format!("{}::{name}", module_path!().split_once("::").unwrap().1);
    let run = Command::new(std::env::current_exe().unwrap())
        .args([&name, "--exact", "--nocapture"])
        .env(ALONE, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{said}{}", String::from_utf8_lossy(&run.stderr));
    assert!(said.contains("1 passed"), "the test ran there: {said}");
}

fn one_runs_again(elr: u64) {
    let esr = 0x25 << 26 | 0x07;
    assert!(is_over(&ExceptionFrame { esr, far: 0xFFFF_FF50_0000_1000, elr }));
}

#[test]
fn a_sum_that_has_not_grown_is_said_once() {
    alone("a_sum_that_has_not_grown_is_said_once", || {
        let lines = |grown| {
            say_run_again(grown);
            SAID.take().len()
        };
        assert_eq!(lines(true), 0, "none ran again");
        one_runs_again(4);
        assert_eq!([lines(true), lines(true), lines(true)], [1, 0, 0]);
        assert_eq!(lines(false), 1, "asked for whatever it is");
        one_runs_again(8);
        assert_eq!([lines(true), lines(true)], [1, 0]);
    });
}

#[test]
fn the_boot_cpu_says_it_after_a_second_and_each_minute_it_grew() {
    alone("the_boot_cpu_says_it_after_a_second_and_each_minute_it_grew", || {
        CPU.set(0);
        let mut said_at = Vec::new();
        for now in 1..=24_000 {
            if now == 5_000 || now == 17_999 {
                one_runs_again(now);
            }
            tick();
            said_at.extend(SAID.take().iter().map(|_| now));
        }
        assert_eq!(said_at, [100, 6_000, 18_000], "100 ticks a second");
        CPU.set(1);
        one_runs_again(4);
        (0..6_000).for_each(|_| tick());
        assert!(SAID.take().is_empty(), "another CPU says nothing");
    });
}
