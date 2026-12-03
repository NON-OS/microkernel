// NONOS Operating System (AGPL-3.0-or-later)
// The kernel's alignment helper, included from the tree so the ordering
// property is proven about the code that computes real addresses. boot_memory
// had its own align_up and align_down, mirrored here beside this one; they went
// with boot_memory when asid_store took over its handoff-time writes.

#[path = "../../../../../src/memory/buddy_alloc/allocator/utils.rs"]
mod buddy_utils;

pub fn buddy_align_up(value: usize, align: usize) -> usize {
    buddy_utils::align_up(value, align)
}
