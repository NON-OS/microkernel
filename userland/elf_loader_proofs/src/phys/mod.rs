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
mod promise;

pub use frames::{
    allocate_frame, deallocate_frame, in_use, map_page_fresh_in_asid, map_page_in_asid, orphans,
    take, with_page_in_asid,
};
pub use leaves::{frame, frame_addr, map, page_in_asid, perms, translate_in_asid, translations};
pub use leaves::{note_relro_in_asid, refuse_relro, relro_in_asid};
pub use machine::{boot, set_free_beyond, total_free_frames, PAGE};
pub use promise::{promised, FramePromise};
