// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/boot/handoff/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/boot/handoff/types/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/boot/handoff/types/framebuffer.rs"]
pub mod framebuffer;

#[path = "../../../../../../../../src/boot/handoff/types/flag_names.rs"]
pub mod flag_names;

pub use constants::{flags, pixel_format, HANDOFF_MAGIC, HANDOFF_VERSION};
pub use constants::{truncate_cmdline, validate_cmdline_len};
pub use framebuffer::FramebufferInfo;
