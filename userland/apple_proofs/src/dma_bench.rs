// NONOS Operating System (AGPL-3.0-or-later)
//! What the memory of a coprocessor stands on outside itself: RAM given out in
//! 4 KiB frames, with a count of those still out, and one DART whose TLB may
//! stick. Each thread has its own, and `alone` runs a test on a new one.

use std::cell::{Cell, RefCell};

use crate::dart::regs::{tcr, ttbr};
use crate::dart::set::{DartSet, Unit};
use crate::dart_unit_model::{Regs, P3_36};
use crate::memory::iommu::IommuError;

const FRAME: usize = 4096;
/// Off a 16 KiB page, so that whoever needs one has to look for it.
const BASE: u64 = 0x9_0000_1000;
const FRAMES: usize = 512;
/// What the DART is named by, and the stream of the coprocessor on it.
pub const DART: (u32, u8) = (0x100, 1);

pub struct AllocFlags;

impl AllocFlags {
    pub const ZERO: Self = AllocFlags;
}

thread_local! {
    static RAM: *mut u8 = Box::leak(vec![0u8; FRAMES * FRAME].into_boxed_slice()).as_mut_ptr();
    static OUT: RefCell<[bool; FRAMES]> = const { RefCell::new([false; FRAMES]) };
    /// Allocations left before the next ones fail.
    static LEFT: Cell<usize> = const { Cell::new(usize::MAX) };
    /// From this address on the kernel does not reach RAM it gives out.
    static HIDDEN: Cell<u64> = const { Cell::new(u64::MAX) };
    /// The PARAMS3 of the DART, read once, when it is first used.
    static WIDE: Cell<u32> = const { Cell::new(P3_36) };
    static REGS: &'static Regs = Box::leak(Box::new(Regs::new(WIDE.get(), 8)));
    static SET: RefCell<DartSet<&'static Regs>> =
        RefCell::new(DartSet::new(vec![Unit::probe(DART.0, regs()).unwrap()]));
}

pub fn alone(test: impl FnOnce() + Send) {
    std::thread::scope(|s| s.spawn(test).join()).unwrap();
}

/// A DART of this PARAMS3, said before anything else of the bench is used.
pub fn params(params3: u32) {
    WIDE.set(params3);
}

pub fn regs() -> &'static Regs {
    REGS.with(|r| *r)
}

pub fn with<T>(
    f: impl FnOnce(&mut DartSet<&'static Regs>) -> Result<T, IommuError>,
) -> Result<T, IommuError> {
    SET.with(|s| f(&mut s.borrow_mut()))
}

/// Whether the stream of the coprocessor is on, by its registers.
pub fn stream_on() -> bool {
    (regs().get(tcr(DART.1)), regs().get(ttbr(DART.1))) != (0, 0)
}

pub fn frames_out() -> usize {
    OUT.with(|o| o.borrow().iter().filter(|&&out| out).count())
}

pub fn fail_allocations_after(left: usize) {
    LEFT.set(left);
}

pub fn hide_ram_from(pa: u64) {
    HIDDEN.set(pa);
}

pub fn alloc_contiguous(count: usize, _: AllocFlags) -> Option<u64> {
    LEFT.set(LEFT.get().checked_sub(1)?);
    OUT.with(|o| {
        let mut out = o.borrow_mut();
        let at = (0..=FRAMES - count).find(|&at| !out[at..at + count].contains(&true))?;
        out[at..at + count].fill(true);
        let pa = BASE + (at * FRAME) as u64;
        let len = count * FRAME;
        // SAFETY: a run of free frames of the RAM of this thread.
        unsafe { span(pa, len as u64)?.write_bytes(0, len) };
        Some(pa)
    })
}

pub fn free_contiguous(pa: u64, count: usize) -> Result<(), IommuError> {
    let at = (pa - BASE) as usize / FRAME;
    OUT.with(|o| {
        let mut out = o.borrow_mut();
        assert!(!out[at..at + count].contains(&false), "a frame given back twice");
        out[at..at + count].fill(false);
    });
    Ok(())
}

pub fn ram<T>(pa: u64) -> Option<*mut T> {
    ram_span(pa, size_of::<T>() as u64).map(|at| at.cast())
}

pub fn ram_span(pa: u64, len: u64) -> Option<*mut u8> {
    if pa.checked_add(len)? > HIDDEN.get() {
        return None;
    }
    span(pa, len)
}

fn span(pa: u64, len: u64) -> Option<*mut u8> {
    let at = pa.checked_sub(BASE)?;
    let inside = at.checked_add(len)? <= (FRAMES * FRAME) as u64;
    inside.then(|| RAM.with(|r| r.wrapping_add(at as usize)))
}
