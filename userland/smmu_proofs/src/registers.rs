// NONOS Operating System (AGPL-3.0-or-later)
//! The register window of the unit, each thread its own.

use crate::memory::addr::PhysAddr;

pub const WINDOW: usize = 0x2_0000;

#[repr(align(65536))]
struct Window([u64; WINDOW / 8]);

thread_local! {
    static REGS: *mut u8 = (&raw mut Box::leak(Box::new(Window([0; WINDOW / 8]))).0).cast();
}

pub fn mapped<T>(va: u64, offset: u64) -> *mut T {
    assert!(offset as usize + size_of::<T>() <= WINDOW);
    (va + offset) as *mut T
}

pub fn map_device_memory(_: PhysAddr, len: usize) -> Result<PhysAddr, ()> {
    assert!(len <= WINDOW);
    Ok(PhysAddr::new(REGS.with(|r| *r as u64)))
}

pub fn reg(offset: u64, value: u32) {
    // SAFETY: inside the window of this thread (`mapped`).
    unsafe { mapped::<u32>(REGS.with(|r| *r as u64), offset).write_volatile(value) }
}

pub fn get<T>(offset: u64) -> T {
    // SAFETY: inside the window of this thread (`mapped`).
    unsafe { mapped::<T>(REGS.with(|r| *r as u64), offset).read_volatile() }
}
