// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/frame_alloc/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/frame_alloc/types/range.rs"]
pub mod range;

pub use range::FrameRange;
