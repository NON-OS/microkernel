// NONOS Operating System (AGPL-3.0-or-later)
//! The frame allocator the loader calls, answered from the model.

pub use crate::phys::{allocate_frame, deallocate_frame, total_free_frames, FramePromise};
