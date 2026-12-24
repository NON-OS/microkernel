// NONOS Operating System (AGPL-3.0-or-later)
//! What usercopy takes from `crate::memory`, over the model.

/// The model's frames are host memory named by their host address, so the
/// directmap starts at zero and reaches every address a descriptor holds.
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
