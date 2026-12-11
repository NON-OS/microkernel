// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/elf/loader/core/load_segment/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/elf/loader/core/load_segment/plan.rs"]
pub mod plan;

#[path = "../../../../../../../../../src/elf/loader/core/load_segment/validate.rs"]
pub mod validate;
