// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/riscv64/boot/hart_id/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/riscv64/boot/hart_id/state.rs"]
pub mod state;

#[path = "../../../../../../../../../src/arch/riscv64/boot/hart_id/store.rs"]
pub mod store;

pub use store::store;
