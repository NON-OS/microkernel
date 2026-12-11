// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/gdt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/gdt/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/arch/x86_64/gdt/fs_gs.rs"]
pub mod fs_gs;

pub use constants::*;
pub use fs_gs::{get_fs_base, get_gs_base, get_kernel_gs_base, set_fs_base, set_gs_base, set_kernel_gs_base, swapgs};
