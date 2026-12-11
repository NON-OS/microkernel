// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/cpu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/arch/cpu/dense_cpu_index.rs"]
pub mod dense_cpu_index;

pub use dense_cpu_index::dense_cpu_index;
