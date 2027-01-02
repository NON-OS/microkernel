// NONOS Operating System (AGPL-3.0-or-later)
//! Resting CPUs, each with a timer of its own, over the time of the bench.
//! Each test uses CPUs of its own, as each CPU has one slot in the kernel.

use crate::bench::{COMPARE, CPU, HZ, NOW};
use crate::rest::{fired, rest, resume};

pub const MS: u64 = HZ / 1_000;
pub const TICK: u64 = 10 * MS;
pub const REST: u64 = 100 * MS;

/// Resting CPUs, each with its timer, at the end of a tick at 5 s.
pub struct Cpus(pub Vec<(usize, u64)>);

impl Cpus {
    pub fn new(ids: &[usize]) -> Self {
        NOW.set(5 * HZ);
        let mut cpus = Cpus(ids.iter().map(|&id| (id, 0)).collect());
        (0..ids.len()).for_each(|i| cpus.ticks(i));
        cpus
    }

    pub fn on(&mut self, i: usize, run: impl FnOnce()) {
        CPU.set(self.0[i].0);
        COMPARE.set(self.0[i].1);
        run();
        self.0[i].1 = COMPARE.get();
    }

    pub fn ticks(&mut self, i: usize) {
        self.on(i, || {
            fired();
            COMPARE.set(NOW.get() + TICK);
        });
    }

    /// How long this CPU then rests.
    pub fn rests(&mut self, i: usize) -> u64 {
        self.on(i, rest);
        self.0[i].1 - NOW.get()
    }

    /// The next timer up to `to` fires, and its CPU rests again.
    pub fn next(&mut self, to: u64) -> bool {
        let (i, at) = self.0.iter().map(|c| c.1).enumerate().min_by_key(|t| t.1).unwrap();
        NOW.set(at.min(to));
        if at <= to {
            self.ticks(i);
            self.on(i, resume);
            self.rests(i);
        }
        at <= to
    }
}
