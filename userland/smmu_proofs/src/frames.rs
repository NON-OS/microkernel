// NONOS Operating System (AGPL-3.0-or-later)
//! The frames of the driver, each thread its own: how many are out, and an
//! allocation that fails when a test says so.

use std::cell::{Cell, RefCell};

use crate::memory::addr::PhysAddr;

const BASE: u64 = 0x9_0000_0000;
const FRAME: usize = 4096;
const FRAMES: usize = 128;

#[repr(align(4096))]
struct Ram([u64; FRAMES * 512]);

thread_local! {
    static RAM: *mut u8 = (&raw mut Box::leak(Box::new(Ram([0; FRAMES * 512]))).0).cast();
    static OUT: RefCell<[bool; FRAMES]> = const { RefCell::new([false; FRAMES]) };
    /// Allocations left before the next ones fail.
    pub static LEFT: Cell<usize> = const { Cell::new(usize::MAX) };
    /// What the device does when an allocation fails: the stream and the
    /// device address it reads.
    pub static READS: Cell<Option<(u32, u64)>> = const { Cell::new(None) };
}

pub fn allocate_frame() -> Option<PhysAddr> {
    let Some(left) = LEFT.get().checked_sub(1) else {
        if let Some((sid, iova)) = READS.get() {
            crate::bench::read(sid, iova);
        }
        return None;
    };
    LEFT.set(left);
    OUT.with_borrow_mut(|out| {
        let at = out.iter().position(|out| !out)?;
        out[at] = true;
        Some(PhysAddr::new(BASE + (at * FRAME) as u64))
    })
}

pub fn deallocate_frame(frame: PhysAddr) -> Result<(), ()> {
    let at = (frame.as_u64() - BASE) as usize / FRAME;
    OUT.with_borrow_mut(|out| assert!(std::mem::take(&mut out[at]), "a frame given back twice"));
    Ok(())
}

pub fn frames_out() -> usize {
    OUT.with_borrow(|out| out.iter().filter(|&&out| out).count())
}

pub fn ram<T>(phys: u64) -> Option<*mut T> {
    let at = phys.checked_sub(BASE)? as usize;
    (at + size_of::<T>() <= FRAMES * FRAME).then(|| RAM.with(|r| r.wrapping_add(at).cast()))
}
