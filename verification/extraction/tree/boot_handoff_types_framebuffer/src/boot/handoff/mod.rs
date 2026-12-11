// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/boot/handoff/` this crate reaches, each included by #[path].

pub mod types;

pub use types::{flags, pixel_format};
pub use types::{truncate_cmdline, validate_cmdline_len, HANDOFF_MAGIC, HANDOFF_VERSION};
pub use types::{FramebufferInfo};
