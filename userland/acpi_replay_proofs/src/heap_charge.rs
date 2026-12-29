// NONOS Operating System (AGPL-3.0-or-later)
//! What the heap of a capsule (nonos_libc) holds for a block: a small block
//! rounded up to its size class, a larger one with its alignment and the
//! words of the free list around it; and how much that heap maps when it
//! starts and may grow to, as capsule_acpi binds it.

use core::alloc::Layout;

#[path = "../../libc/src/heap/size_class.rs"]
pub mod size_class;

/// What the heap maps when it starts (growth.rs `FLOOR`).
pub const FLOOR: usize = 1 << 20;
/// What the heap has mapped once it doubled three times from FLOOR: the
/// start it had before, half its cap.
pub const GROWN: usize = 8 * FLOOR;
/// The cap of a capsule that asks for no more, as capsule_acpi does (init.rs).
pub const CAP: usize = 16 << 20;
/// The most the size classes keep freed, all of them full.
pub const KEPT: usize = size_class::SIZES * size_class::KEEP;

const GROWTH: &str = include_str!("../../libc/src/heap/growth.rs");
const INIT: &str = include_str!("../../libc/src/heap/init.rs");

/// Whether FLOOR and CAP are still the heap's own.
pub fn figures_hold() -> bool {
    GROWTH.contains("pub const FLOOR: usize = 1 << 20;")
        && INIT.contains("pub const INITIAL_HEAP_SIZE: usize = 16 * 1024 * 1024;")
}

/// The bytes the heap holds for a block of `l`.
pub fn charged(l: Layout) -> usize {
    match size_class::class(l) {
        Some((_, made)) => made.size(),
        None => l.size() + l.align() + 4 * size_of::<usize>(),
    }
}
