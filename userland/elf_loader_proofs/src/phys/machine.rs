// NONOS Operating System (AGPL-3.0-or-later)
//! The frames, the leaves over them and what is free, one machine per test thread.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::types::PagePermissions;

pub const PAGE: usize = 4096;

#[repr(C, align(4096))]
pub(super) struct Frame(pub(super) [u8; PAGE]);

pub(super) struct Machine {
    pub(super) frames: Box<[Frame]>,
    pub(super) leaves: BTreeMap<(u32, u64), (usize, PagePermissions)>,
    pub(super) translations: u64,
    pub(super) allocated: Vec<bool>,
    /// The RELRO span noted for each address space, and whether a note is refused.
    pub(super) relro: BTreeMap<u32, (u64, u64)>,
    pub(super) relro_refused: bool,
}

thread_local! {
    static MACHINE: RefCell<Option<Machine>> = const { RefCell::new(None) };
    /// Free frames the machine has beyond the model, which
    /// total_free_frames reports with them: plenty unless a test says not.
    static BEYOND: core::cell::Cell<usize> = const { core::cell::Cell::new(1 << 20) };
}

/// Free frames the machine has beyond those of the model, until the next call.
pub fn set_free_beyond(frames: usize) {
    BEYOND.with(|b| b.set(frames));
}

/// The model free frames and those beyond it, as the allocator counts them.
pub fn total_free_frames() -> usize {
    let own = with(|m| m.allocated.iter().filter(|a| !**a).count());
    own + BEYOND.with(|b| b.get())
}

/// A fresh machine of `count` zeroed frames and no mappings.
pub fn boot(count: usize) {
    set_free_beyond(1 << 20);
    let frames = (0..count).map(|_| Frame([0; PAGE])).collect::<Vec<_>>().into_boxed_slice();
    MACHINE.with(|m| {
        *m.borrow_mut() = Some(Machine {
            frames,
            leaves: BTreeMap::new(),
            translations: 0,
            allocated: vec![false; count],
            relro: BTreeMap::new(),
            relro_refused: false,
        })
    });
}

pub(super) fn with<R>(f: impl FnOnce(&mut Machine) -> R) -> R {
    MACHINE.with(|m| f(m.borrow_mut().as_mut().expect("phys::boot first")))
}
