// NONOS Operating System (AGPL-3.0-or-later)
//! The stand-in counts its rest from its last tick, whatever it did since.

use crate::bench::{DEAF_UP_TO, NOW};
use crate::rest::resume;
use crate::resting_cpus::{Cpus, MS, TICK};

/// Two ticks from its last tick, not from when its work ended.
#[test]
fn work_after_its_tick_does_not_keep_the_stand_in_from_the_next_look() {
    for worked in [0, 1, 5, 9].map(|ms| ms * MS) {
        DEAF_UP_TO.set(11);
        let mut cpus = Cpus::new(&[12]);
        let looked = NOW.get();
        NOW.set(looked + worked);
        cpus.rests(0);
        let at = cpus.0[0].1;
        assert!(at <= looked + 2 * TICK, "worked {}: {} ms", worked / MS, (at - looked) / MS);
    }
}

/// An interrupt just before the end of a rest that began off the grid.
#[test]
fn an_interrupt_at_the_end_of_the_rest_does_not_put_the_look_off() {
    DEAF_UP_TO.set(13);
    let mut cpus = Cpus::new(&[14]);
    let mut looked = NOW.get();
    NOW.set(looked + MS / 10);
    cpus.rests(0);
    let to = looked + 2 * TICK + MS / 20;
    while cpus.next(to) {
        looked = NOW.get();
    }
    cpus.on(0, resume);
    cpus.rests(0);
    let at = cpus.0[0].1;
    assert!(at <= looked + 2 * TICK + MS, "{} ms", (at - looked) / MS);
}
