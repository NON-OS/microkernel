// NONOS Operating System (AGPL-3.0-or-later)
//! `crate::arch::aarch64::mmu` rebuilt from the files of the kernel, unmodified;
//! the TLB flush and the linker symbols of the image are host stand-ins. The
//! per-thread stacks (`thread_stacks`) and the runtime uncached and
//! translation paths are not mounted: the boot tables do not reach them.

// A `#[path]` file not named mod.rs lends no directory: children restated.
pub mod alias;
#[path = "../../../../../../src/arch/aarch64/mmu/attributes"]
pub mod attributes {
    mod constructors;
    mod descriptor;
    mod kind;
    mod page;
    mod pte;

    pub use kind::MemoryType;
    pub use page::PageAttributes;
    pub use pte::*;
}
#[path = "../../../../../../src/arch/aarch64/mmu/boot_devices.rs"]
mod boot_devices;
#[path = "../../../../../../src/arch/aarch64/mmu/cut_l3.rs"]
mod cut_l3;
#[path = "../../../../../../src/arch/aarch64/mmu/direct_map.rs"]
mod direct_map;
#[path = "../../../../../../src/arch/aarch64/mmu/geometry.rs"]
mod geometry;
#[path = "../../../../../../src/arch/aarch64/mmu/granule"]
pub mod granule {
    pub mod align;
    pub mod constants;
    mod index;
    mod kind;
    mod size;

    pub use kind::Granule;
}
mod image_bounds;
#[path = "../../../../../../src/arch/aarch64/mmu/image_l3.rs"]
mod image_l3;
#[path = "../../../../../../src/arch/aarch64/mmu/image_map.rs"]
mod image_map;
#[path = "../../../../../../src/arch/aarch64/mmu/kernel_va.rs"]
pub mod kernel_va;
#[path = "../../../../../../src/arch/aarch64/mmu/l1_span.rs"]
mod l1_span;
#[path = "../../../../../../src/arch/aarch64/mmu/l2_pool.rs"]
mod l2_pool;
#[path = "../../../../../../src/arch/aarch64/mmu/l3_tables.rs"]
mod l3_tables;
pub mod leaves;
#[path = "../../../../../../src/arch/aarch64/mmu/map.rs"]
mod map;
#[path = "../../../../../../src/arch/aarch64/mmu/one_to_one.rs"]
mod one_to_one;
pub mod probe;
pub mod probe_high;
pub mod probe_window;
#[path = "../../../../../../src/arch/aarch64/mmu/ram_map.rs"]
mod ram_map;
#[path = "../../../../../../src/arch/aarch64/mmu/stack_window.rs"]
mod stack_window;
#[path = "../../../../../../src/arch/aarch64/mmu/state.rs"]
mod state;
#[path = "../../../../../../src/arch/aarch64/mmu/table"]
pub mod table {
    mod entry;
    mod leaf;
    mod page_table;
    mod walk;

    pub use leaf::leaf_entry;
    pub use page_table::PageTable;
    pub use walk::walk_page_tables;
}
#[path = "../../../../../../src/arch/aarch64/mmu/tables_build.rs"]
mod tables_build;
pub mod text_guard;
#[path = "../../../../../../src/arch/aarch64/mmu/unmap.rs"]
mod unmap;

pub use attributes::{MemoryType, PageAttributes};
pub use kernel_va::image_pa;
pub use stack_window::{CPU_SLOTS, STACK_SIZE};

mod tlb {
    /// The host has no TLB; the tables are read back directly.
    pub fn flush_tlb_page(_virt: u64) {}
}
