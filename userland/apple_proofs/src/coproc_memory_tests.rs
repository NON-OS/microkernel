// NONOS Operating System (AGPL-3.0-or-later)
//! The memory of a coprocessor against a model domain and frame pool: an address
//! it asks for is used only when aligned, inside its window and clear of
//! every run, else the lowest free address is; sizes round up to 16 KiB;
//! address 0 is never given; a refused map frees its memory and a stranded
//! one is kept until it is unmapped; and stop unmaps every run before its memory goes back,
//! keeping any whose unmap fails. A file lent is written before it is mapped.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::apple::coproc_memory::*;
use crate::apple::rtkit_session::Buffers;

thread_local! {
    /// What was done to runs, in order.
    static DONE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn note(what: &'static str) {
    DONE.with(|d| d.borrow_mut().push(what));
}

#[derive(Default)]
pub struct Space {
    pub maps: BTreeMap<u64, (u64, u64)>,
    pub next: Option<Mapped>,
    pub stuck: bool,
}

impl DmaSpace for Space {
    fn map(&mut self, iova: u64, pa: u64, len: u64) -> Mapped {
        note("map");
        let r = self.next.take().unwrap_or(Mapped::Yes);
        if r != Mapped::No {
            assert!(self.maps.iter().all(|(&a, &(_, l))| iova + len <= a || a + l <= iova));
            self.maps.insert(iova, (pa, len));
        }
        r
    }
    fn unmap(&mut self, iova: u64, len: u64) -> bool {
        if self.stuck {
            return false;
        }
        assert_eq!(self.maps.remove(&iova).map(|m| m.1), Some(len), "an unmap of no run");
        true
    }
}

#[derive(Default)]
pub struct Frames {
    pub next: u64,
    pub out: BTreeMap<u64, u64>,
    /// What was written, by run.
    pub written: BTreeMap<u64, Vec<u8>>,
}

impl DmaFrames for Frames {
    fn take(&mut self, len: u64) -> Option<u64> {
        let pa = 0x8_0000_0000 + self.next;
        self.next += len;
        self.out.insert(pa, len);
        Some(pa)
    }
    fn write(&mut self, pa: u64, bytes: &[u8]) {
        assert!(self.out.get(&pa).is_some_and(|&l| bytes.len() as u64 <= l), "past the run");
        note("write");
        self.written.insert(pa, bytes.to_vec());
    }
    fn give_back(&mut self, pa: u64, len: u64) {
        assert_eq!(self.out.remove(&pa), Some(len), "memory given back twice or wrong");
    }
}

pub const WINDOW: (u64, u64) = (0, 0x100_0000);

fn memory() -> CoprocMemory<Space, Frames> {
    CoprocMemory::new(Space::default(), Frames::default(), WINDOW).unwrap()
}

#[test]
fn an_asked_address_is_used_only_when_aligned_inside_and_clear() {
    let mut m = memory();
    assert_eq!(m.give(1, 0x1000, Some(0x8_0000)), Some(0x8_0000), "rounded to one run");
    assert_eq!(m.runs().next().unwrap().len, RUN);
    for bad in [0x8_1000, 0x8_0000, 0xff_c000, 0x100_0000, !(RUN - 1), 0] {
        let got = m.give(2, 0x8000, Some(bad)).unwrap();
        assert_ne!(got, bad, "{bad:#x} taken");
    }
    let runs: Vec<Run> = m.runs().collect();
    assert_eq!(runs[1].iova, RUN, "the lowest free address, never 0");
    for (i, r) in runs.iter().enumerate() {
        assert!(r.iova >= RUN && r.iova + r.len <= WINDOW.1 && r.iova % RUN == 0);
        assert!(runs[..i].iter().all(|o| r.iova + r.len <= o.iova || o.iova + o.len <= r.iova));
    }
    assert_eq!(m.give(3, 0, None), None, "nothing for zero bytes");
}

#[test]
fn a_refused_map_frees_its_memory_and_a_stranded_one_never_does() {
    let mut m = memory();
    m.space.next = Some(Mapped::No);
    assert_eq!(m.give(1, RUN, None), None);
    assert!(m.frames.out.is_empty());
    m.space.next = Some(Mapped::Stranded);
    assert_eq!(m.give(1, RUN, None), None);
    assert_eq!((m.frames.out.len(), m.stranded), (1, 1), "kept out of the allocator");
    let kept = m.runs().next().unwrap();
    assert_eq!(
        m.give(1, RUN, Some(kept.iova)).map(|a| a == kept.iova),
        Some(false),
        "never given again"
    );
    m.space.stuck = true;
    assert_eq!(m.stop(), 2);
    m.space.stuck = false;
    assert_eq!(m.stop(), 0);
    assert!(m.frames.out.is_empty(), "freed once unmapped");
}

#[test]
fn stop_unmaps_every_run_before_its_memory_goes_back_or_keeps_it() {
    let mut m = memory();
    for _ in 0..3 {
        m.give(1, 3 * RUN, None).unwrap();
    }
    m.space.stuck = true;
    assert_eq!(m.stop(), 3);
    assert_eq!(m.frames.out.len(), 3, "nothing freed while still mapped");
    m.space.stuck = false;
    assert_eq!(m.stop(), 0);
    assert!(m.frames.out.is_empty() && m.space.maps.is_empty() && m.runs().count() == 0);
}

#[test]
fn a_full_set_of_runs_or_window_gives_nothing() {
    let mut m = memory();
    for _ in 0..RUNS_MAX {
        assert!(m.give(1, RUN, None).is_some());
    }
    assert_eq!(m.give(1, RUN, None), None);
    let mut small = CoprocMemory::new(Space::default(), Frames::default(), (0, 2 * RUN)).unwrap();
    assert_eq!(small.give(1, RUN, None), Some(RUN));
    assert_eq!(small.give(1, RUN, None), None, "the window is full");
    assert!(CoprocMemory::new(Space::default(), Frames::default(), (0, RUN)).is_none());
}

#[test]
fn a_file_lent_is_written_whole_before_it_is_mapped_and_kept_until_stop() {
    let mut m = memory();
    m.give(1, RUN, None).unwrap();
    let file: Vec<u8> = (0..RUN as usize + 5).map(|i| i as u8).collect();
    DONE.take();
    let at = m.lend(&file).unwrap();
    assert_eq!(DONE.take(), ["write", "map"]);
    let run = m.runs().last().unwrap();
    assert_eq!((run.iova, run.len), (at, 2 * RUN));
    assert_eq!(m.space.maps[&at].0, run.pa);
    assert_eq!(m.frames.written[&run.pa], file);
    assert_eq!(m.lend(&[]), None, "nothing for an empty file");
    assert_eq!(m.stop(), 0);
    assert!(m.frames.out.is_empty());
}

#[test]
fn the_lowest_gap_that_fits_is_found_between_runs() {
    let mut m = memory();
    for at in [2 * RUN, 5 * RUN, 9 * RUN] {
        assert_eq!(m.give(1, RUN, Some(at)), Some(at));
    }
    let given: Vec<_> = [1, 2, 3, 1, 1].map(|n| m.give(1, n * RUN, None).unwrap() / RUN).into();
    assert_eq!(given, [1, 3, 6, 10, 11], "each gap filled to its last run");
    let mut odd = CoprocMemory::new(Space::default(), Frames::default(), (1, 3 * RUN + 5)).unwrap();
    let all: Vec<_> = std::iter::from_fn(|| odd.give(1, RUN, None)).collect();
    assert_eq!(all, [RUN, 2 * RUN], "whole runs of the window alone");
}
