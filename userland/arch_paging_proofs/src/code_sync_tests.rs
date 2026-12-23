// NONOS Operating System (AGPL-3.0-or-later)
//! Code written to a page is what every CPU then fetches, over a model of the
//! caches between a write and a fetch, for each kind CTR_EL0 can describe.

use crate::arch::aarch64::cpu::{
    code_sync::{sync, Maintain},
    SYNCED,
};
use crate::descriptor::{aarch64::leaf, flags};

const LINES: usize = 4096 / 16;
const PAGE: u64 = 0x4_0000;

/// One page, by lines of 16 bytes: false is what the frame held before.
struct Machine {
    ctr: u64,
    /// At the point of unification.
    memory: [bool; LINES],
    /// What each of two CPUs holds of it. The first runs the maintenance.
    icache: [[bool; LINES]; 2],
    cleaned: Vec<usize>,
    /// With what a fetch the CPU makes on its own accord brings back in.
    dropped: Vec<(usize, bool)>,
    /// What the first CPU has fetched ahead.
    ahead: [bool; LINES],
}

impl Machine {
    fn new(ctr: u64) -> Self {
        let old = [false; LINES];
        let (cleaned, dropped) = (vec![], vec![]);
        Machine { ctr, memory: old, icache: [old; 2], cleaned, dropped, ahead: old }
    }
    fn line(&self, shift: u32) -> usize {
        4 << (self.ctr >> shift & 0xf)
    }
    fn span(&self, at: u64, bytes: usize) -> std::ops::Range<usize> {
        assert_eq!(at % bytes as u64, 0);
        let first = (at - PAGE) as usize / 16;
        first..first + bytes / 16
    }
    fn has(&self, bit: u32) -> bool {
        self.ctr >> bit & 1 == 1
    }
}

impl Maintain for Machine {
    fn clean(&mut self, at: u64) {
        let span = self.span(at, self.line(16));
        self.cleaned.extend(span);
    }
    fn invalidate(&mut self, at: u64) {
        // By another address than the fetch, it finds the line only in a PIPT.
        if self.ctr >> 14 & 3 == 3 {
            let memory = self.memory;
            let span = self.span(at, self.line(0));
            self.dropped.extend(span.map(|i| (i, memory[i])));
        }
    }
    fn invalidate_all(&mut self) {
        self.dropped.extend(self.memory.into_iter().enumerate());
    }
    fn complete(&mut self) {
        for (i, held) in self.dropped.drain(..) {
            self.icache.iter_mut().for_each(|cache| cache[i] = held);
        }
        let all = 0..if self.has(28) { LINES } else { 0 };
        self.cleaned.drain(..).chain(all).for_each(|i| self.memory[i] = true);
        if self.has(29) {
            self.icache = [self.memory; 2];
        }
    }
    fn refetch(&mut self) {
        self.ahead = self.icache[0];
    }
}

fn ctr(idc: u64, dic: u64, l1ip: u64, dmin: u64, imin: u64) -> u64 {
    dic << 29 | idc << 28 | dmin << 16 | l1ip << 14 | imin
}

#[test]
fn every_cpu_fetches_what_was_written() {
    for bits in 0..8 {
        // Lines of 16 to 256 bytes, the two kinds not of one size.
        for (dmin, imin) in (2..=6).flat_map(|d| (2..=6).map(move |i| (d, i))) {
            let mut m = Machine::new(ctr(bits & 1, bits >> 1 & 1, 2 | bits >> 2, dmin, imin));
            sync(m.ctr, PAGE, 4096, &mut m);
            let all = [true; LINES];
            assert!(m.icache == [all; 2] && m.ahead == all, "CTR_EL0 {:#x}", m.ctr);
        }
    }
}

#[test]
fn only_a_page_el0_may_run_is_brought_into_step() {
    let of = |flags| {
        SYNCED.take();
        leaf(0x8000, flags);
        SYNCED.take()
    };
    let code = flags::PRESENT | flags::USER;
    assert_eq!(of(code), [(0x8000, 0x1000)]);
    assert_eq!(of(code | flags::HUGE), [(0x8000, 0x20_0000)]);
    for other in [code | flags::NO_EXECUTE, flags::USER, flags::PRESENT] {
        assert_eq!(of(other), []);
    }
}
