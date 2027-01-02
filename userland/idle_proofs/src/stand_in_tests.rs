// NONOS Operating System (AGPL-3.0-or-later)
//! Resting CPUs over time while the boot CPU has its interrupts masked: when
//! one of them looks at the sleepers, and that none goes without its tick.

use crate::bench::{DEAF_UP_TO, NOW};
use crate::rest::resume;
use crate::resting_cpus::{Cpus, MS, REST, TICK};

#[test]
fn woken_without_work_a_cpu_still_ticks_at_the_end_of_its_rest() {
    for every in [3, 7, 25, 60].map(|ms| ms * MS) {
        let mut cpus = Cpus::new(&[5]);
        assert_eq!(cpus.rests(0), REST);
        let from = NOW.get();
        while cpus.rests(0) > every {
            assert!(NOW.get() < from + 2 * REST, "woken each {} ms, it never ticks", every / MS);
            NOW.set(NOW.get() + every);
            cpus.on(0, resume);
        }
        assert!(cpus.0[0].1 <= from + REST);
        NOW.set(cpus.0[0].1);
        cpus.ticks(0);
        assert_eq!(cpus.rests(0), REST, "after its tick it rests anew");
    }
}

#[test]
fn a_cpu_that_did_not_start_is_passed_over() {
    let mut cpus = Cpus::new(&[8, 9, 10]);
    DEAF_UP_TO.set(7);
    assert_eq!([2, 1, 0].map(|i| cpus.rests(i)), [REST, REST, 2 * TICK]);
}

/// Every wait between two looks at the sleepers is two ticks at most,
/// whatever wakes the CPUs in between. The others rest on.
#[test]
fn one_cpu_looks_at_the_sleepers_every_two_ticks() {
    let mut cpus = Cpus::new(&[1, 6, 7]);
    assert_eq!([0, 1, 2].map(|i| cpus.rests(i)), [2 * TICK, REST, REST]);
    let (mut seed, mut looked) = (0x9e37_79b9_7f4a_7c15u64, NOW.get());
    let mut draw = |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    for step in 0..20_000 {
        let to = NOW.get() + draw(15 * MS);
        while cpus.next(to) {
            assert!(NOW.get() <= looked + 2 * TICK, "step {step}: nobody looked");
            looked = NOW.get();
        }
        let woken = draw(3) as usize;
        cpus.on(woken, resume);
        cpus.rests(woken);
    }
}
