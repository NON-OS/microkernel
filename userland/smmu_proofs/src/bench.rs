// NONOS Operating System (AGPL-3.0-or-later)
//! One SMMUv3 that runs while the driver waits: it takes its
//! commands in order, keeps what it translated in a TLB until told to drop
//! it, and can stop answering. Each thread has its own.

use std::cell::{Cell, RefCell};

pub use crate::frames::*;
pub use crate::registers::*;

use crate::arch::fdt::find::smmu::SmmuInfo;
use crate::smmu::encode::pte;
use crate::smmu::{bring_up, describe};
use crate::watch::{COMMANDS, CR0_SEEN, STE_SEEN, STUCK};

thread_local! {
    /// Commands the unit takes before it stops answering.
    pub static ANSWERS: Cell<usize> = const { Cell::new(usize::MAX) };
    /// ASID, device page and physical page, as the unit last walked them.
    static TLB: RefCell<Vec<(u64, u64, u64)>> = const { RefCell::new(Vec::new()) };
}

/// An SMMUv3 as the one of QEMU describes itself, and the driver on it.
pub fn start() {
    describe_unit();
    bring_up().unwrap();
}

pub fn describe_unit() {
    describe_as(true, 106, 109);
}

pub fn describe_as(coherent: bool, eventq_intid: u32, gerror_intid: u32) {
    reg(0x00, 1 << 1 | 0b10 << 2 | 1 << 4 | 1 << 12 | 0b01 << 27);
    reg(0x04, 16 | 8 << 21 | 7 << 16);
    reg(0x14, 1 << 4 | 0b101);
    let (base, size) = (0x905_0000, WINDOW as u64);
    // SAFETY: nothing is at `base`: the registers are those of this thread.
    unsafe {
        let info = SmmuInfo { base, size, phandle: 1, coherent, eventq_intid, gerror_intid };
        describe(info, None);
    }
}

pub fn word(phys: u64) -> u64 {
    // SAFETY: inside the RAM of this thread (`ram`), 8-byte aligned.
    unsafe { ram::<u64>(phys).unwrap().read_volatile() }
}

/// What the unit could fetch from here on.
pub fn publish() {
    STE_SEEN.with_borrow_mut(|seen| {
        if let Some((sid, all)) = seen {
            all.extend(entry(*sid).map(|at| (word(at), word(at + 8))));
        }
    });
}

pub fn until(mut done: impl FnMut() -> bool) -> bool {
    done() || {
        unit();
        done()
    }
}

/// The unit catches up with its registers and its command queue.
fn unit() {
    let answers = |at| STUCK.get() != Some(at);
    CR0_SEEN.with_borrow_mut(|seen| seen.push(get(0x20)));
    for (at, of) in [(0x24, 0x20), (0x54, 0x50)].into_iter().filter(|(at, _)| answers(*at)) {
        reg(at, get(of));
    }
    if answers(0x44) {
        reg(0x44, get::<u32>(0x44) & !(1 << 31));
    }
    let (base, prod) = (get::<u64>(0x90), get::<u32>(0x98));
    let (queue, size) = (base & 0xf_ffff_ffff_f000, 1u32 << (base & 0x1f));
    let mut cons = get::<u32>(0x9c);
    while cons != prod {
        let Some(left) = ANSWERS.get().checked_sub(1) else { return };
        ANSWERS.set(left);
        let command = word(queue + u64::from(cons % size) * 16);
        COMMANDS.with_borrow_mut(|all| all.push(command & 0xff));
        TLB.with_borrow_mut(|tlb| match command & 0xff {
            0x11 => tlb.retain(|(asid, ..)| *asid != command >> 48),
            0x30 => tlb.clear(),
            _ => {}
        });
        cons = (cons + 1) % (2 * size);
        reg(0x9c, cons);
    }
}

/// Where the entry of stream `sid` lies; None without a table for it.
fn entry(sid: u32) -> Option<u64> {
    let l1 = word((get::<u64>(0x80) & 0xf_ffff_ffff_ffc0) + u64::from(sid >> 6) * 8);
    (l1 & 0x1f != 0).then_some((l1 & !0x3f) + u64::from(sid & 63) * 64)
}

/// The context descriptor stream `sid` translates through, by the tables in
/// RAM alone; None while it aborts.
pub fn descriptor(sid: u32) -> Option<u64> {
    let ste = word(entry(sid)?);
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
