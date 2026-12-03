// NONOS Operating System (AGPL-3.0-or-later)
// The kernel's alignment helpers, included from the tree so the ordering
// property is proven about the code that computes real addresses. Each module
// defines its own align_up and align_down; they are mirrored together because
// the interesting statements are about the differences between them.

#[path = "../../../../../src/memory/buddy_alloc/allocator/utils.rs"]
mod buddy_utils;

pub fn buddy_align_up(value: usize, align: usize) -> usize {
    buddy_utils::align_up(value, align)
}
