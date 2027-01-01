// NONOS Operating System (AGPL-3.0-or-later)
//! One SMMUv3 that runs while the driver waits: it takes its
//! commands in order, keeps what it translated in a TLB until told to drop
//! it, and can stop answering. Each thread has its own.

use std::cell::{Cell, RefCell};

pub use crate::frames::*;

use crate::arch::fdt::find::smmu::SmmuInfo;
use crate::memory::addr::PhysAddr;
use crate::smmu::encode::pte;
use crate::smmu::{bring_up, describe};

const WINDOW: usize = 0x2_0000;

#[repr(align(65536))]
struct Window([u64; WINDOW / 8]);

thread_local! {
    static REGS: *mut u8 = (&raw mut Box::leak(Box::new(Window([0; WINDOW / 8]))).0).cast();
    /// Commands the unit takes before it stops answering.
    pub static ANSWERS: Cell<usize> = const { Cell::new(usize::MAX) };
    /// ASID, device page and physical page, as the unit last walked them.
    static TLB: RefCell<Vec<(u64, u64, u64)>> = const { RefCell::new(Vec::new()) };
}

pub fn mapped<T>(va: u64, offset: u64) -> *mut T {
    assert!(offset as usize + size_of::<T>() <= WINDOW);
    (va + offset) as *mut T
}

pub fn map_device_memory(_: PhysAddr, len: usize) -> Result<PhysAddr, ()> {
    assert!(len <= WINDOW);
    Ok(PhysAddr::new(REGS.with(|r| *r as u64)))
}

/// An SMMUv3 as the one of QEMU describes itself, and the driver on it.
pub fn start() {
    describe_unit();
    bring_up().unwrap();
}

pub fn describe_unit() {
    reg(0x00, 1 << 1 | 0b10 << 2 | 1 << 4 | 1 << 12 | 0b01 << 27);
    reg(0x04, 16 | 8 << 21 | 7 << 16);
    reg(0x14, 1 << 4 | 0b101);
    let (eventq_intid, gerror_intid) = (106, 109);
    let (base, size) = (0x905_0000, WINDOW as u64);
    // SAFETY: nothing is at `base`: the registers are those of this thread.
    unsafe {
        let info = SmmuInfo { base, size, phandle: 1, coherent: true, eventq_intid, gerror_intid };
        describe(info, None);
    }
}

pub fn reg(offset: u64, value: u32) {
    // SAFETY: inside the window of this thread (`mapped`).
    unsafe { mapped::<u32>(REGS.with(|r| *r as u64), offset).write_volatile(value) }
}

pub fn get<T>(offset: u64) -> T {
    // SAFETY: inside the window of this thread (`mapped`).
    unsafe { mapped::<T>(REGS.with(|r| *r as u64), offset).read_volatile() }
}

fn word(phys: u64) -> u64 {
    // SAFETY: inside the RAM of this thread (`ram`), 8-byte aligned.
    unsafe { ram::<u64>(phys).unwrap().read_volatile() }
}

pub fn publish() {}

pub fn until(mut done: impl FnMut() -> bool) -> bool {
    done() || {
        unit();
        done()
    }
}

/// The unit catches up with its registers and its command queue.
fn unit() {
    reg(0x24, get(0x20));
    reg(0x54, get(0x50));
    reg(0x44, get::<u32>(0x44) & !(1 << 31));
    let (base, prod) = (get::<u64>(0x90), get::<u32>(0x98));
    let (queue, size) = (base & 0xf_ffff_ffff_f000, 1u32 << (base & 0x1f));
    let mut cons = get::<u32>(0x9c);
    while cons != prod {
        let Some(left) = ANSWERS.get().checked_sub(1) else { return };
        ANSWERS.set(left);
        let command = word(queue + u64::from(cons % size) * 16);
        TLB.with_borrow_mut(|tlb| match command & 0xff {
            0x11 => tlb.retain(|(asid, ..)| *asid != command >> 48),
            0x30 => tlb.clear(),
            _ => {}
        });
        cons = (cons + 1) % (2 * size);
        reg(0x9c, cons);
    }
}

/// The context descriptor stream `sid` translates through, by the tables in
/// RAM alone; None while it aborts.
pub fn descriptor(sid: u32) -> Option<u64> {
    let l1 = word((get::<u64>(0x80) & 0xf_ffff_ffff_ffc0) + u64::from(sid >> 6) * 8);
    let ste = (l1 & 0x1f != 0).then(|| word((l1 & !0x3f) + u64::from(sid & 63) * 64))?;
    (ste & 0b1111 == 0b1011).then_some(ste & 0xf_ffff_ffff_ffc0)
}

/// What stream `sid` reaches at `iova`: from the TLB, or walked and kept.
pub fn read(sid: u32, iova: u64) -> Option<u64> {
    let cd = descriptor(sid)?;
    let (asid, page) = (word(cd) >> 48, iova >> 12);
    let held =
        |tlb: &Vec<(u64, u64, u64)>| tlb.iter().find(|e| (e.0, e.1) == (asid, page)).map(|e| e.2);
    if let Some(pa) = TLB.with_borrow(held) {
        return Some(pa);
    }
    let mut at = word(cd + 8);
    for level in 1..=3 {
        let e = word(at + pte::level_index(iova, level) as u64 * 8);
        at = pte::is_valid(e).then(|| pte::address(e))?;
    }
    TLB.with_borrow_mut(|tlb| tlb.push((asid, page, at)));
    Some(at)
}
