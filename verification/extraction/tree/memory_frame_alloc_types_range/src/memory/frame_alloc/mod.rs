// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/frame_alloc/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/frame_alloc/constants.rs"]
pub mod constants;

#[path = "../../../../../../../src/memory/frame_alloc/error/mod.rs"]
pub mod error;

pub mod types;

pub use error::{FrameAllocError, FrameResult};
pub use types::{FrameRange};
