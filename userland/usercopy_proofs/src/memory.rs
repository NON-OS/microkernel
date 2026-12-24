// NONOS Operating System (AGPL-3.0-or-later)
//! What usercopy takes from `crate::memory`, over the model.

/// The model's frames are host memory named by their host address, so the
/// directmap starts at zero and reaches every address a descriptor holds.
/// The heap as a capsule load asks it: its constants as they ship, and the
/// bytes free, which a test sets for its thread.
pub mod heap {
    use std::cell::Cell;

    pub use crate::heap_constants as constants;

    thread_local! {
        static FREE: Cell<usize> = const { Cell::new(1 << 30) };
    }

    pub struct Allocator;

    impl Allocator {
        pub fn free_bytes(&self) -> usize {
            FREE.with(Cell::get)
        }
    }

    pub fn get_allocator() -> &'static Allocator {
        &Allocator
    }

    /// The bytes the heap has free, for this thread.
    pub fn hold_free(bytes: usize) {
        FREE.with(|f| f.set(bytes));
    }
}

pub mod layout {
    pub const DIRECTMAP_BASE: u64 = 0;
    pub const DIRECTMAP_SIZE: u64 = 1 << 52;
}

pub mod paging {
    pub mod constants {
        pub const PTE_ADDR_MASK: u64 = crate::arch::paging::descriptor::ADDR_MASK;
    }
}

pub mod phys {
    /// Whether `[start, end)` lies inside one frame the model made as memory.
    pub fn covers_ram(start: u64, end: u64) -> bool {
        crate::model::covers_ram(start, end)
    }
}
