// NONOS Operating System (AGPL-3.0-or-later)
//! Physical memory as consecutive 4 KiB frames, and one address space
//! 4 KiB leaves over them, per test thread.
//!
//! Frame `i + 1` follows frame `i` in memory as the next-fit allocator hands
//! frames out (src/memory/phys/allocator/alloc.rs:42-50), so a store that
//! runs off the end of frame `i` lands in frame `i + 1` here as it would on
//! the machine.

mod frames;
mod leaves;
mod machine;

pub use frames::{map_page_in_asid, map_page_fresh_in_asid, allocate_frame, deallocate_frame, orphans, in_use, with_page_in_asid, take};
pub use leaves::{map, perms, translations, frame, frame_addr, translate_in_asid, page_in_asid};
pub use machine::{PAGE, set_free_beyond, total_free_frames, boot};
